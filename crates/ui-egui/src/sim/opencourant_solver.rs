//! OpenCourant explicit dynamic FEA deck exporter, Courant CFL estimator, and external CLI parser.

use std::fmt::Write as _;

use tanit_engine::doc::sim_study::{BlastEquationModel, DynamicEventKind, SimResults, SimulationStudy, TimeHistorySample};

use super::solver::make_result_field;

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
        let standoff_m = ((cfg.blast_origin_mm[0] * cfg.blast_origin_mm[0]
            + cfg.blast_origin_mm[1] * cfg.blast_origin_mm[1]
            + cfg.blast_origin_mm[2] * cfg.blast_origin_mm[2])
            .sqrt()
            * 0.001)
        .max(0.25);
        let peak_kpa = conwep_overpressure_kpa(f64::from(standoff_m), cfg.blast_tnt_kg, cfg.blast_model);
        let _ = writeln!(out, "# CONWEP/JWL Reference Peak Overpressure: {:.2} kPa", peak_kpa);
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

/// Parse external OpenCourant / OpenRadioss output files from `work_dir` (no built-in fallback).
pub fn parse_opencourant_work_dir(
    work_dir: &std::path::Path,
    _study: &SimulationStudy,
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
            let err_lines: Vec<&str> = log_txt.lines().filter(|l| l.contains("ERROR")).take(4).collect();
            return Err(format!("OpenCourant/Radioss reported error: {}", err_lines.join(" | ")));
        }
        return Err(format!(
            "OpenCourant finished ({}) but did not write nodal ASCII results (opencourant_results.out).",
            log_path.file_name().and_then(|n| n.to_str()).unwrap_or("log")
        ));
    }

    Err("missing OpenCourant output file (opencourant_results.out).".to_string())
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
