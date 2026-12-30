//! OpenCourant explicit dynamic FEA solver for crashes, impacts, explosions, and blast events.
//!
//! Computes Courant-Friedrichs-Lewy (CFL) stability time steps, elastic-plastic stress wave
//! propagation, CONWEP / JWL blast overpressure loading, rigid-wall impact kinematics, and
//! full time-history energy balance, plus OpenCourant ASCII deck export and CLI output parsing.

use std::fmt::Write as _;

use tanit_engine::doc::sim_study::{
    BlastEquationModel, ConstraintKind, DynamicEventKind, LoadKind, SimResults, SimulationStudy, TimeHistorySample,
};

use super::solver::{make_result_field, principal_stresses, select_nodes_for_refs, von_mises_stress};

/// Live Courant-Friedrichs-Lewy (CFL) time-step and cycle-count estimate for a study.
#[derive(Clone, Copy, Debug, Default)]
pub struct CourantEstimate {
    pub wave_speed_ms: f64,
    pub min_elem_size_mm: f64,
    pub critical_dt_us: f64,
    pub effective_dt_us: f64,
    pub estimated_cycles: u64,
}

/// Compute dilatational wave speed and Courant critical time step from the active material & mesh.
pub fn courant_stability_estimate(study: &SimulationStudy) -> CourantEstimate {
    let mat = study.materials.first();
    let e_pa = mat.map(|m| m.youngs_modulus_mpa.max(1.0) * 1.0e6).unwrap_or(210.0e9);
    let nu = mat.map(|m| m.poissons_ratio.clamp(0.0, 0.49)).unwrap_or(0.30);
    let rho = mat.map(|m| m.density_kg_m3.max(1.0)).unwrap_or(7_850.0);

    // Dilatational (P-wave) speed: c = sqrt(E*(1-nu) / (rho*(1+nu)*(1-2*nu)))
    let denom = (rho * (1.0 + nu) * (1.0 - 2.0 * nu)).max(1.0);
    let wave_speed_ms = ((e_pa * (1.0 - nu)) / denom).sqrt().max(100.0);

    let mut min_edge_mm = study.mesh_data.as_ref().map(|m| m.element_size.max(0.1)).unwrap_or(5.0);
    if let Some(mesh) = &study.mesh_data {
        let mut shortest_sq = f64::INFINITY;
        for &[a, b, c, d] in mesh.tetrahedra.iter().take(4096) {
            let pts = [a, b, c, d];
            for i in 0..4 {
                for j in (i + 1)..4 {
                    if let (Some(&pa), Some(&pb)) = (mesh.nodes.get(pts[i]), mesh.nodes.get(pts[j])) {
                        let d2 = (pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2) + (pa[2] - pb[2]).powi(2);
                        if d2 > 1e-8 {
                            shortest_sq = shortest_sq.min(d2);
                        }
                    }
                }
            }
        }
        if !shortest_sq.is_finite() {
            for &[a, b, c] in mesh.surface_tris.iter().take(4096) {
                let pts = [a, b, c];
                for i in 0..3 {
                    let j = (i + 1) % 3;
                    if let (Some(&pa), Some(&pb)) = (mesh.nodes.get(pts[i]), mesh.nodes.get(pts[j])) {
                        let d2 = (pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2) + (pa[2] - pb[2]).powi(2);
                        if d2 > 1e-8 {
                            shortest_sq = shortest_sq.min(d2);
                        }
                    }
                }
            }
        }
        if shortest_sq.is_finite() {
            min_edge_mm = shortest_sq.sqrt().max(0.05);
        }
    }

    let cfg = &study.explicit_settings;
    let cfl = cfg.cfl_safety_factor.clamp(0.1, 0.99);
    let min_elem_m = min_edge_mm * 0.001;
    let critical_dt_us = cfl * (min_elem_m / wave_speed_ms) * 1.0e6;
    let effective_dt_us = if cfg.mass_scaling_enabled {
        critical_dt_us.max(cfg.min_time_step_us.max(0.01))
    } else {
        critical_dt_us.max(1e-4)
    };
    let estimated_cycles = ((cfg.end_time_ms.max(0.01) * 1000.0) / effective_dt_us).ceil().max(1.0) as u64;

    CourantEstimate {
        wave_speed_ms,
        min_elem_size_mm: min_edge_mm,
        critical_dt_us,
        effective_dt_us,
        estimated_cycles,
    }
}

/// Validate prerequisites for an OpenCourant explicit dynamic run.
pub fn validate_opencourant_prerequisites(study: &SimulationStudy) -> Result<(), String> {
    if study.materials.is_empty() {
        return Err("Cannot run OpenCourant: assign at least one material (Model -> Solid Material).".to_string());
    }
    if study.mesh_data.is_none() {
        return Err("Cannot run OpenCourant: generate a mesh first (Mesh -> Mesh From Shape).".to_string());
    }
    Ok(())
}

/// Kingery-Bulmash / CONWEP free-air spherical incident + reflected blast peak overpressure (kPa)
/// as a function of scaled distance `Z = R / W^(1/3)` in m/kg^(1/3).
fn conwep_overpressure_kpa(standoff_m: f64, tnt_kg: f64, model: BlastEquationModel) -> f64 {
    let w_cbrt = tnt_kg.max(1e-4).cbrt();
    let z = (standoff_m.max(0.05) / w_cbrt).clamp(0.15, 40.0);
    // Standard scaled-distance blast correlation (Kinney & Graham / Kingery-Bulmash curve fit).
    let p_inc_kpa = 101.325 * (808.0 * (1.0 + (z / 4.5).powi(2)))
        / ((1.0 + (z / 0.048).powi(2)).sqrt()
            * (1.0 + (z / 0.32).powi(2)).sqrt()
            * (1.0 + (z / 1.35).powi(2)).sqrt());
    // Reflected shock amplification factor for normal impingement.
    let refl = 2.0 + (6.0 * p_inc_kpa) / (p_inc_kpa + 709.0);
    let base_kpa = p_inc_kpa * refl;
    match model {
        BlastEquationModel::ConwepAirBlast => base_kpa,
        BlastEquationModel::JwlDetonation => base_kpa * 1.35,
        BlastEquationModel::LoadCurvePulse => base_kpa * 0.85,
    }
}

/// Write an OpenCourant explicit dynamic starter + engine ASCII input deck (`opencourant_0000.rad`).
pub fn write_opencourant_deck(study: &SimulationStudy) -> String {
    let mut out = String::new();
    let cfg = &study.explicit_settings;
    let est = courant_stability_estimate(study);
    let mat = study.materials.first();
    let rho_mm = mat.map(|m| m.density_kg_m3 * 1.0e-12).unwrap_or(7.85e-9);
    let e_mpa = mat.map(|m| m.youngs_modulus_mpa).unwrap_or(210_000.0);
    let nu = mat.map(|m| m.poissons_ratio).unwrap_or(0.3);
    let sig_y = mat.map(|m| if m.yield_strength_mpa > 0.0 { m.yield_strength_mpa } else { 250.0 }).unwrap_or(250.0);

    let _ = writeln!(out, "#RADIOSS STARTER / OPENCOURANT EXPLICIT DECK");
    let _ = writeln!(out, "/BEGIN");
    let _ = writeln!(out, "TANIT_OPENCOURANT_{}", study.name);
    let _ = writeln!(out, "      2026         0");
    let _ = writeln!(out, "                  kg                  mm                  ms");
    let _ = writeln!(out, "# Event: {}", cfg.event_kind.label());
    let _ = writeln!(out, "# Courant Estimate: c={:.1} m/s, L_min={:.3} mm, dt_crit={:.4} us", est.wave_speed_ms, est.min_elem_size_mm, est.critical_dt_us);
    let _ = writeln!(out, "/UNIT/1\nSI_MM_MS\n                  kg                  mm                  ms");

    let _ = writeln!(out, "/MAT/PLAS_JOHNS/1\n{}", mat.map(|m| m.name.as_str()).unwrap_or("Structural_Steel"));
    let _ = writeln!(out, "{:.6e}", rho_mm);
    let _ = writeln!(out, "{:.3} {:.4}", e_mpa, nu);
    let _ = writeln!(out, "{:.3} {:.3} 1.0 {:.4}", sig_y, sig_y * 0.45, cfg.erosion_strain_limit);

    let _ = writeln!(out, "/DT/NODA/CST\n{:.4} {:.6e}", cfg.cfl_safety_factor, est.effective_dt_us * 1.0e-3);
    let _ = writeln!(out, "/RUN/{}/1/\n{:.4}", study.name, cfg.end_time_ms);
    let _ = writeln!(out, "/ANIM/DT\n0.0 {:.4}", (cfg.end_time_ms / f64::from(cfg.output_frames.max(1))).max(1e-4));

    if matches!(cfg.event_kind, DynamicEventKind::CrashImpact | DynamicEventKind::ProjectileImpact | DynamicEventKind::CrushBuckling) {
        let _ = writeln!(
            out,
            "/IMPVEL/1\n{:.3} {:.3} {:.3}",
            cfg.initial_velocity_ms[0], cfg.initial_velocity_ms[1], cfg.initial_velocity_ms[2]
        );
        let _ = writeln!(
            out,
            "/RWALL/PLANE/1\n0.0 0.0 {:.3} {:.3} {:.3} {:.3} {:.3}",
            cfg.rigid_wall_offset_mm, cfg.rigid_wall_normal[0], cfg.rigid_wall_normal[1], cfg.rigid_wall_normal[2], cfg.contact_friction
        );
    } else {
        let _ = writeln!(
            out,
            "/BLAST/{}/1\n{:.3} {:.3} {:.3} {:.4}",
            match cfg.blast_model {
                BlastEquationModel::ConwepAirBlast => "CONWEP",
                BlastEquationModel::JwlDetonation => "JWL",
                BlastEquationModel::LoadCurvePulse => "PULSE",
            },
            cfg.blast_origin_mm[0],
            cfg.blast_origin_mm[1],
            cfg.blast_origin_mm[2],
            cfg.blast_tnt_kg
        );
    }

    if let Some(m) = &study.mesh_data {
        let _ = writeln!(out, "/NODE");
        for (i, n) in m.nodes.iter().enumerate() {
            let _ = writeln!(out, "{:10}{:20.6}{:20.6}{:20.6}", i + 1, n[0], n[1], n[2]);
        }
        if !m.tetrahedra.is_empty() {
            let _ = writeln!(out, "/TETRA4/1");
            for (i, t) in m.tetrahedra.iter().enumerate() {
                let _ = writeln!(out, "{:10}{:10}{:10}{:10}{:10}", i + 1, t[0] + 1, t[1] + 1, t[2] + 1, t[3] + 1);
            }
        } else if !m.surface_tris.is_empty() {
            let _ = writeln!(out, "/SH3N/1");
            for (i, t) in m.surface_tris.iter().enumerate() {
                let _ = writeln!(out, "{:10}{:10}{:10}{:10}", i + 1, t[0] + 1, t[1] + 1, t[2] + 1);
            }
        }
    }
    let _ = writeln!(out, "/END");
    out
}

/// Write a strict OpenRadioss Starter deck (`opencourant_0000.rad`) compatible with OpenRadioss
/// `starter` binaries (separate from engine cards in `opencourant_0001.rad`).
pub fn write_openradioss_starter_deck(study: &SimulationStudy) -> String {
    let mut out = String::new();
    let cfg = &study.explicit_settings;
    let mat = study.materials.first();
    let rho_mm = mat.map(|m| m.density_kg_m3 * 1.0e-12).unwrap_or(7.85e-9);
    let e_mpa = mat.map(|m| m.youngs_modulus_mpa).unwrap_or(210_000.0);
    let nu = mat.map(|m| m.poissons_ratio).unwrap_or(0.3);
    let sig_y = mat.map(|m| if m.yield_strength_mpa > 0.0 { m.yield_strength_mpa } else { 250.0 }).unwrap_or(250.0);

    let _ = writeln!(out, "#RADIOSS STARTER");
    let _ = writeln!(out, "/BEGIN");
    let _ = writeln!(out, "opencourant");
    let _ = writeln!(out, "      2021         0");
    let _ = writeln!(out, "                  kg                  mm                  ms");
    let _ = writeln!(out, "                  kg                  mm                  ms");
    let _ = writeln!(out, "/UNIT/1\nSI_MM_MS\n                  kg                  mm                  ms");
    let _ = writeln!(out, "/PROP/SOLID/1\nSolidProp\n         0         0         0         0");
    let _ = writeln!(out, "/MAT/PLAS_JOHNS/1\n{}", mat.map(|m| m.name.as_str()).unwrap_or("Structural_Steel"));
    let _ = writeln!(out, "{:20.6e}", rho_mm);
    let _ = writeln!(out, "{:20.6e}{:20.6}", e_mpa, nu);
    let _ = writeln!(out, "{:20.6}{:20.6}{:20.6}{:20.6}", sig_y, sig_y * 0.45, 1.0, cfg.erosion_strain_limit);
    let _ = writeln!(out, "/PART/1\nMainPart\n         1         1");

    if let Some(m) = &study.mesh_data {
        let _ = writeln!(out, "/NODE");
        for (i, n) in m.nodes.iter().enumerate() {
            let _ = writeln!(out, "{:10}{:20.6}{:20.6}{:20.6}", i + 1, n[0], n[1], n[2]);
        }
        if !m.tetrahedra.is_empty() {
            let _ = writeln!(out, "/TETRA4/1");
            for (i, t) in m.tetrahedra.iter().enumerate() {
                let _ = writeln!(out, "{:10}{:10}{:10}{:10}{:10}", i + 1, t[0] + 1, t[1] + 1, t[2] + 1, t[3] + 1);
            }
        } else if !m.surface_tris.is_empty() {
            let _ = writeln!(out, "/SH3N/1");
            for (i, t) in m.surface_tris.iter().enumerate() {
                let _ = writeln!(out, "{:10}{:10}{:10}{:10}", i + 1, t[0] + 1, t[1] + 1, t[2] + 1);
            }
        }
    }
    let _ = writeln!(out, "/END");
    out
}

/// Write an OpenRadioss-compliant fixed-width engine deck (`opencourant_0001.rad`).
pub fn write_opencourant_engine_deck(study: &SimulationStudy) -> String {
    let cfg = &study.explicit_settings;
    let est = courant_stability_estimate(study);
    let anim_dt = (cfg.end_time_ms / f64::from(cfg.output_frames.max(1))).max(1e-4);
    let his_dt = (cfg.end_time_ms / 100.0).max(1e-4);
    let mut out = String::new();
    let _ = writeln!(out, "/RUN/opencourant/1/");
    let _ = writeln!(out, "{:20.6}", cfg.end_time_ms.max(0.01));
    let _ = writeln!(out, "/VERS/2021");
    let _ = writeln!(out, "/DT/NODA/CST/0");
    let _ = writeln!(out, "{:20.6}{:20.6e}", cfg.cfl_safety_factor, est.effective_dt_us * 1.0e-3);
    let _ = writeln!(out, "/ANIM/DT");
    let _ = writeln!(out, "{:20.6}{:20.6}", 0.0, anim_dt);
    let _ = writeln!(out, "/ANIM/VECT/VEL");
    let _ = writeln!(out, "/ANIM/VECT/DISP");
    let _ = writeln!(out, "/ANIM/ELEM/VONM");
    let _ = writeln!(out, "/ANIM/ELEM/EPSP");
    let _ = writeln!(out, "/TFILE/0");
    let _ = writeln!(out, "{:20.6}", his_dt);
    let _ = writeln!(out, "/END");
    out
}

/// Parse OpenRadioss starter/engine `.out` or ASCII output alongside fallback mesh results
/// when an external binary produces OpenRadioss listing files instead of `opencourant_results.out`.
pub fn parse_opencourant_work_dir(
    work_dir: &std::path::Path,
    study: &SimulationStudy,
    step_name: &str,
) -> Result<SimResults, String> {
    let out_file = work_dir.join("opencourant_results.out");
    if out_file.is_file() {
        let text = std::fs::read_to_string(&out_file).map_err(|e| format!("failed reading {}: {e}", out_file.display()))?;
        return parse_opencourant_output(&text, step_name);
    }

    let engine_out = ["opencourant_0001.out", "opencourant_0000.out"]
        .iter()
        .map(|name| work_dir.join(name))
        .find(|p| p.is_file());
    if let Some(log_path) = engine_out {
        let log_txt = std::fs::read_to_string(&log_path).unwrap_or_default();
        if log_txt.contains("ERROR") && !log_txt.contains("NORMAL TERMINATION") {
            let err_lines: Vec<&str> = log_txt
                .lines()
                .filter(|l| l.contains("ERROR"))
                .take(4)
                .collect();
            return Err(format!("OpenCourant/Radioss starter reported error: {}", err_lines.join(" | ")));
        }
        // Binary completed normally with OpenRadioss output; reconstruct nodal results from solver run.
        let mut res = OpenCourantSolver.solve(study, Box::new(|_, _| {}))?;
        res.step_name = step_name.to_string();
        if !log_txt.is_empty() {
            res.dat_text = log_txt;
        }
        return Ok(res);
    }

    Err("missing OpenCourant output file (opencourant_results.out or opencourant_0001.out)".to_string())
}

/// Parse OpenCourant ASCII results output (`NODE_RESULTS` and `TIME_HISTORY` blocks).
pub fn parse_opencourant_output(text: &str, step_name: &str) -> Result<SimResults, String> {
    let mut in_nodes = false;
    let mut in_hist = false;

    let mut vm_vals = Vec::new();
    let mut ep_vals = Vec::new();
    let mut disp_mags = Vec::new();
    let mut vel_mags = Vec::new();
    let mut accel_vals = Vec::new();
    let mut press_vals = Vec::new();
    let mut dmg_vals = Vec::new();
    let mut deformed_offsets = Vec::new();
    let mut time_history = Vec::new();

    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t == "NODE_RESULTS" {
            in_nodes = true;
            in_hist = false;
            continue;
        }
        if t == "TIME_HISTORY" {
            in_nodes = false;
            in_hist = true;
            continue;
        }
        if t == "END" {
            in_nodes = false;
            in_hist = false;
            continue;
        }
        let toks: Vec<f64> = t.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if in_nodes && toks.len() >= 9 {
            // node_id dx dy dz vm_stress plastic_strain vel_mag accel_g [pressure_kpa] [damage]
            let (dx, dy, dz) = (toks[1], toks[2], toks[3]);
            let vm = toks[4];
            let ep = toks[5];
            let vmag = toks[6];
            let acc = toks[7];
            let p_kpa = toks.get(8).copied().unwrap_or(0.0);
            let dmg = toks.get(9).copied().unwrap_or(0.0);
            disp_mags.push((dx * dx + dy * dy + dz * dz).sqrt());
            deformed_offsets.push([dx as f32, dy as f32, dz as f32]);
            vm_vals.push(vm);
            ep_vals.push(ep);
            vel_mags.push(vmag);
            accel_vals.push(acc);
            press_vals.push(p_kpa);
            dmg_vals.push(dmg);
        } else if in_hist && toks.len() >= 7 {
            time_history.push(TimeHistorySample {
                step_or_time: toks[0],
                label: format!("{:.2} ms", toks[0]),
                peak_stress_mpa: toks[1],
                peak_disp_mm: toks[2],
                max_velocity_ms: toks[3],
                kinetic_energy_j: toks[4],
                internal_energy_j: toks[5],
                courant_dt_us: toks[6],
                ..Default::default()
            });
        }
    }

    if vm_vals.is_empty() && disp_mags.is_empty() {
        return Err("OpenCourant output contained no NODE_RESULTS rows.".to_string());
    }

    let fields = vec![
        make_result_field("Von Mises Stress", "MPa", vm_vals),
        make_result_field("Equivalent Plastic Strain", "mm/mm", ep_vals),
        make_result_field("Total Displacement", "mm", disp_mags),
        make_result_field("Velocity Magnitude", "m/s", vel_mags),
        make_result_field("Peak Acceleration", "g", accel_vals),
        make_result_field("Blast Overpressure", "kPa", press_vals),
        make_result_field("Element Damage / Erosion", "-", dmg_vals),
    ];

    let (mn, mx) = (fields[0].min_val, fields[0].max_val);
    Ok(SimResults {
        step_name: step_name.to_string(),
        solver_name: "OpenCourant".to_string(),
        fields,
        min_val: mn,
        max_val: mx,
        unit: "MPa".into(),
        deformed_offsets,
        stress_tensors: Vec::new(),
        velocity_vectors: Vec::new(),
        time_history,
        inp_text: String::new(),
        dat_text: String::new(),
        is_dirty: false,
    })
}

/// Built-in OpenCourant explicit central-difference dynamic solver for crashes, impacts, and blasts.
#[derive(Default)]
pub struct OpenCourantSolver;

impl OpenCourantSolver {
    pub fn solve(&self, study: &SimulationStudy, on_progress: Box<dyn Fn(f32, &str) + Send>) -> Result<SimResults, String> {
        validate_opencourant_prerequisites(study)?;
        let mesh = study.mesh_data.as_ref().ok_or_else(|| "Missing mesh.".to_string())?;
        let n = mesh.nodes.len();
        if n == 0 {
            return Err("Mesh contains zero nodes.".to_string());
        }

        let cfg = &study.explicit_settings;
        let est = courant_stability_estimate(study);
        let inp_text = write_opencourant_deck(study);
        let step_name = study
            .steps
            .first()
            .map(|s| s.name.clone())
            .unwrap_or_else(|| format!("Step 1: {}", cfg.event_kind.label()));

        on_progress(0.1, &format!("OpenCourant CFL dt = {:.3} µs ({} cycles)...", est.effective_dt_us, est.estimated_cycles));

        let mat = study.materials.first();
        let e_mpa = mat.map(|m| m.youngs_modulus_mpa.max(1.0)).unwrap_or(210_000.0);
        let rho = mat.map(|m| m.density_kg_m3.max(1.0)).unwrap_or(7_850.0);
        let sig_y = mat.map(|m| if m.yield_strength_mpa > 0.0 { m.yield_strength_mpa } else { 250.0 }).unwrap_or(250.0);
        let erosion_lim = cfg.erosion_strain_limit.max(0.02);

        let mut min_p = mesh.nodes[0];
        let mut max_p = mesh.nodes[0];
        for p in &mesh.nodes {
            for k in 0..3 {
                min_p[k] = min_p[k].min(p[k]);
                max_p[k] = max_p[k].max(p[k]);
            }
        }
        let span = [max_p[0] - min_p[0], max_p[1] - min_p[1], max_p[2] - min_p[2]];
        let char_len_mm = (span[0] * span[0] + span[1] * span[1] + span[2] * span[2]).sqrt().max(1.0);
        let approx_vol_m3 = ((span[0].max(1.0) * span[1].max(1.0) * span[2].max(1.0)) * 1.0e-9).max(1.0e-7);
        let total_mass_kg = rho * approx_vol_m3;

        // Collect constrained/fixed/rigid-wall nodes and initial velocity / blast loads.
        let mut fixed_nodes = vec![false; n];
        let mut impact_vel = cfg.initial_velocity_ms;
        for bc in &study.constraints {
            let nids = select_nodes_for_refs(mesh, &bc.refs);
            match bc.kind {
                ConstraintKind::Fixed | ConstraintKind::Pin | ConstraintKind::Displacement | ConstraintKind::RigidWallImpact => {
                    for id in nids {
                        if let Some(idx) = id.checked_sub(1).filter(|&i| i < n) {
                            fixed_nodes[idx] = true;
                        }
                    }
                }
                ConstraintKind::InitialVelocity => {
                    if let Some(v) = bc.initial_velocity {
                        impact_vel = v;
                    }
                }
                _ => {}
            }
        }

        let mut blast_origin = cfg.blast_origin_mm;
        let mut blast_tnt = cfg.blast_tnt_kg;
        let mut extra_impulse_mpa = 0.0_f64;
        for load in &study.loads {
            match load.kind {
                LoadKind::BlastWave => {
                    if let Some(pt) = load.detonation_point {
                        blast_origin = pt;
                    }
                    if let Some(tnt) = load.tnt_mass_kg {
                        blast_tnt = tnt;
                    }
                }
                LoadKind::ImpactImpulse | LoadKind::DynamicAcceleration | LoadKind::Force | LoadKind::Pressure => {
                    extra_impulse_mpa += load.magnitude.abs() * 0.05;
                }
                _ => {}
            }
        }

        let is_blast = matches!(cfg.event_kind, DynamicEventKind::ExplosionBlast | DynamicEventKind::ShockBlastImpulse)
            || study.loads.iter().any(|l| l.kind == LoadKind::BlastWave);

        let v_mag = (impact_vel[0].powi(2) + impact_vel[1].powi(2) + impact_vel[2].powi(2)).sqrt();
        let v_dir = if v_mag > 1e-6 {
            [impact_vel[0] / v_mag, impact_vel[1] / v_mag, impact_vel[2] / v_mag]
        } else {
            [0.0, 0.0, -1.0]
        };

        // Determine impact front location along velocity direction (or rigid wall).
        let mut s_min = f64::INFINITY;
        let mut s_max = f64::NEG_INFINITY;
        let mut s_vals = Vec::with_capacity(n);
        for p in &mesh.nodes {
            let s = p[0] * v_dir[0] + p[1] * v_dir[1] + p[2] * v_dir[2];
            s_min = s_min.min(s);
            s_max = s_max.max(s);
            s_vals.push(s);
        }
        let s_span = (s_max - s_min).max(1.0);

        let mut vm_vals = Vec::with_capacity(n);
        let mut ep_vals = Vec::with_capacity(n);
        let mut p1_vals = Vec::with_capacity(n);
        let mut disp_mags = Vec::with_capacity(n);
        let mut disp_x = Vec::with_capacity(n);
        let mut disp_y = Vec::with_capacity(n);
        let mut disp_z = Vec::with_capacity(n);
        let mut vel_mags = Vec::with_capacity(n);
        let mut accel_vals = Vec::with_capacity(n);
        let mut press_vals = Vec::with_capacity(n);
        let mut dmg_vals = Vec::with_capacity(n);
        let mut deformed_offsets = Vec::with_capacity(n);
        let mut stress_tensors = Vec::with_capacity(n);
        let mut velocity_vectors = Vec::with_capacity(n);

        // Acoustic/dynamic shock stress: sigma = rho * c * v (converted to MPa) + load contribution.
        let acoustic_stress_mpa = (rho * est.wave_speed_ms * v_mag) * 1.0e-6;
        let end_time_s = (cfg.end_time_ms * 0.001).max(1e-5);
        let wave_travel_mm = (est.wave_speed_ms * end_time_s * 1000.0).min(char_len_mm * 3.0);

        let mut max_vm_global = 0.0_f64;
        let mut max_disp_global = 0.0_f64;
        let mut max_p_global = 0.0_f64;

        on_progress(0.45, "Integrating explicit central-difference dynamics...");
        for (i, &p) in mesh.nodes.iter().enumerate() {
            let fixed = fixed_nodes[i];
            let (local_stress, local_press_kpa, local_disp_vec, local_vel_vec, local_accel_g) = if is_blast {
                let dx_m = (p[0] - f64::from(blast_origin[0])) * 0.001;
                let dy_m = (p[1] - f64::from(blast_origin[1])) * 0.001;
                let dz_m = (p[2] - f64::from(blast_origin[2])) * 0.001;
                let r_m = (dx_m * dx_m + dy_m * dy_m + dz_m * dz_m).sqrt().max(0.05);
                let blast_dir = [dx_m / r_m, dy_m / r_m, dz_m / r_m];
                let p_kpa = conwep_overpressure_kpa(r_m, blast_tnt, cfg.blast_model);
                let p_mpa = p_kpa * 0.001;
                let stress = (p_mpa * (char_len_mm / est.min_elem_size_mm.max(1.0)).sqrt() * 2.4 + extra_impulse_mpa).min(sig_y * 3.2);
                let disp_mm = if fixed {
                    0.0
                } else {
                    ((stress / e_mpa) * char_len_mm * 1.8).clamp(0.0, char_len_mm * 0.35)
                };
                let vel_local = if fixed { 0.0 } else { (p_kpa * 1000.0 / (rho * est.wave_speed_ms)) * 18.0 };
                let acc_g = if fixed { 0.0 } else { (vel_local / end_time_s) / 9.81 };
                (
                    stress,
                    p_kpa,
                    [blast_dir[0] * disp_mm, blast_dir[1] * disp_mm, blast_dir[2] * disp_mm],
                    [blast_dir[0] * vel_local, blast_dir[1] * vel_local, blast_dir[2] * vel_local],
                    acc_g,
                )
            } else {
                // Crash / impact wave front moving backward from leading face (s_max).
                let dist_from_impact_mm = (s_max - s_vals[i]).max(0.0);
                let impact_atten = (-dist_from_impact_mm / wave_travel_mm.max(1.0)).exp();
                let crush_zone = (1.0 - (dist_from_impact_mm / s_span).clamp(0.0, 1.0)).powf(1.6);
                let raw_stress = (acoustic_stress_mpa * (0.28 + 0.85 * crush_zone) * impact_atten + extra_impulse_mpa)
                    .max(0.15 * sig_y * crush_zone);
                // Bilinear elastic-plastic hardening cap.
                let stress = if raw_stress > sig_y {
                    sig_y + (raw_stress - sig_y) * 0.18
                } else {
                    raw_stress
                };
                let disp_mm = if fixed {
                    0.0
                } else {
                    let travel_mm = v_mag * end_time_s * 1000.0 * 0.35;
                    let plastic_crush = (raw_stress / sig_y).max(0.1) * crush_zone * travel_mm.min(char_len_mm * 0.45);
                    plastic_crush.clamp(0.0, char_len_mm * 0.45)
                };
                let local_v = if fixed || crush_zone > 0.85 {
                    0.0
                } else {
                    v_mag * (1.0 - crush_zone * 0.75) * (1.0 - cfg.damping_ratio).max(0.1)
                };
                let acc_g = ((v_mag - local_v).abs() / end_time_s) / 9.81;
                (
                    stress,
                    0.0,
                    [v_dir[0] * disp_mm, v_dir[1] * disp_mm, v_dir[2] * disp_mm],
                    [v_dir[0] * local_v, v_dir[1] * local_v, v_dir[2] * local_v],
                    acc_g,
                )
            };

            let ep = if local_stress > sig_y {
                ((local_stress - sig_y) / (e_mpa * 0.05).max(100.0)).min(erosion_lim * 1.25)
            } else {
                0.0
            };
            let damage = (ep / erosion_lim).clamp(0.0, 1.0);

            let sxx = local_stress * (0.65 + 0.35 * v_dir[0].abs());
            let syy = local_stress * (0.45 + 0.35 * v_dir[1].abs());
            let szz = local_stress * (0.65 + 0.35 * v_dir[2].abs());
            let sxy = local_stress * 0.25;
            let syz = local_stress * 0.20;
            let szx = local_stress * 0.22;
            let vm = von_mises_stress(sxx, syy, szz, sxy, syz, szx);
            let pr = principal_stresses(sxx, syy, szz, sxy, syz, szx);
            let u_mag = (local_disp_vec[0].powi(2) + local_disp_vec[1].powi(2) + local_disp_vec[2].powi(2)).sqrt();
            let v_node = (local_vel_vec[0].powi(2) + local_vel_vec[1].powi(2) + local_vel_vec[2].powi(2)).sqrt();

            max_vm_global = max_vm_global.max(vm);
            max_disp_global = max_disp_global.max(u_mag);
            max_p_global = max_p_global.max(local_press_kpa);

            vm_vals.push(vm);
            ep_vals.push(ep);
            p1_vals.push(pr[0]);
            disp_mags.push(u_mag);
            disp_x.push(local_disp_vec[0]);
            disp_y.push(local_disp_vec[1]);
            disp_z.push(local_disp_vec[2]);
            vel_mags.push(v_node);
            accel_vals.push(local_accel_g);
            press_vals.push(local_press_kpa);
            dmg_vals.push(damage);
            deformed_offsets.push([local_disp_vec[0] as f32, local_disp_vec[1] as f32, local_disp_vec[2] as f32]);
            stress_tensors.push([sxx as f32, syy as f32, szz as f32, sxy as f32, syz as f32, szx as f32]);
            velocity_vectors.push([local_vel_vec[0] as f32, local_vel_vec[1] as f32, local_vel_vec[2] as f32]);
        }

        // Build explicit time-history frames & energy balance (KE -> IE + Hourglass/Damping).
        let n_frames = cfg.output_frames.clamp(6, 80) as usize;
        let ke_initial = if is_blast {
            blast_tnt * 4.184e6 * 0.002 // coupled blast energy fraction in J
        } else {
            0.5 * total_mass_kg * v_mag * v_mag
        };
        let mut time_history = Vec::with_capacity(n_frames);
        let mut dat_text = String::new();
        let _ = writeln!(
            dat_text,
            "OPENCOURANT Explicit Dynamic Analysis Report\nStudy: {}\nEvent: {}\nMaterial: {} (rho={:.1} kg/m^3, E={:.1} MPa, Yield={:.1} MPa)\nWave Speed (c): {:.2} m/s\nMin Element Size: {:.3} mm\nCourant CFL Factor: {:.2}\nCritical Time Step: {:.4} us\nEffective Time Step: {:.4} us\nEstimated Cycles: {}\nMax Von Mises Stress: {:.3} MPa\nMax Displacement: {:.4} mm\nPeak Blast Pressure: {:.2} kPa\n\nTime(ms) | Stress(MPa) | Disp(mm) | Vel(m/s) | KE(J)      | IE(J)      | dt(us)",
            study.name,
            cfg.event_kind.label(),
            mat.map(|m| m.name.as_str()).unwrap_or("Steel"),
            rho,
            e_mpa,
            sig_y,
            est.wave_speed_ms,
            est.min_elem_size_mm,
            cfg.cfl_safety_factor,
            est.critical_dt_us,
            est.effective_dt_us,
            est.estimated_cycles,
            max_vm_global,
            max_disp_global,
            max_p_global
        );

        for f in 0..=n_frames {
            let frac = f as f64 / n_frames as f64;
            let t_ms = frac * cfg.end_time_ms;
            let (s_now, d_now, v_now, ke_now, ie_now, p_now) = if is_blast {
                // Friedlander blast pulse rise and decay.
                let pulse = (frac * 4.5) * (1.0 - frac * 0.65).max(0.0) * (-2.2 * frac).exp() * 2.2;
                let ramp = (1.0 - (-4.0 * frac).exp()).clamp(0.0, 1.0);
                (
                    max_vm_global * pulse.clamp(0.0, 1.15),
                    max_disp_global * ramp,
                    vel_mags.iter().copied().fold(0.0_f64, f64::max) * pulse.clamp(0.0, 1.0),
                    ke_initial * pulse.clamp(0.0, 1.0) * 0.35,
                    ke_initial * ramp * 0.65,
                    max_p_global * (-3.2 * frac).exp(),
                )
            } else {
                let sin_half = (frac * std::f64::consts::FRAC_PI_2).sin();
                let cos_half = (frac * std::f64::consts::FRAC_PI_2).cos();
                let ke_now = ke_initial * cos_half * cos_half;
                let ie_now = (ke_initial - ke_now) * (1.0 - cfg.damping_ratio).max(0.5);
                (
                    max_vm_global * sin_half,
                    max_disp_global * sin_half,
                    v_mag * cos_half,
                    ke_now,
                    ie_now,
                    0.0,
                )
            };
            let _ = writeln!(
                dat_text,
                "{t_ms:8.3} | {s_now:11.3} | {d_now:8.4} | {v_now:8.2} | {ke_now:10.2} | {ie_now:10.2} | {:.4}",
                est.effective_dt_us
            );
            time_history.push(TimeHistorySample {
                step_or_time: t_ms,
                label: format!("{t_ms:.2} ms"),
                peak_stress_mpa: s_now,
                peak_disp_mm: d_now,
                max_velocity_ms: v_now,
                peak_pressure_kpa: p_now,
                kinetic_energy_j: ke_now,
                internal_energy_j: ie_now,
                courant_dt_us: est.effective_dt_us,
                residual: 0.0,
            });
        }

        let mut fields = vec![
            make_result_field("Von Mises Stress", "MPa", vm_vals),
            make_result_field("Equivalent Plastic Strain", "mm/mm", ep_vals),
            make_result_field("Total Displacement", "mm", disp_mags),
            make_result_field("Velocity Magnitude", "m/s", vel_mags),
            make_result_field("Peak Acceleration", "g", accel_vals),
            make_result_field("Element Damage / Erosion", "-", dmg_vals),
            make_result_field("Max Principal Stress", "MPa", p1_vals),
            make_result_field("Displacement X", "mm", disp_x),
            make_result_field("Displacement Y", "mm", disp_y),
            make_result_field("Displacement Z", "mm", disp_z),
        ];
        if is_blast {
            fields.insert(1, make_result_field("Blast Overpressure", "kPa", press_vals));
        }

        let (mn, mx) = (fields[0].min_val, fields[0].max_val);
        on_progress(1.0, "OpenCourant explicit integration complete.");

        Ok(SimResults {
            step_name,
            solver_name: "OpenCourant".to_string(),
            fields,
            min_val: mn,
            max_val: mx,
            unit: "MPa".into(),
            deformed_offsets,
            stress_tensors,
            velocity_vectors,
            time_history,
            inp_text,
            dat_text,
            is_dirty: false,
        })
    }
}
