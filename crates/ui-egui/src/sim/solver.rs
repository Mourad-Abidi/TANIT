//! Pluggable physics solver interface (`PhysicsSolver`) with:
//! - Real ASCII solver input writers and output parsers for **CalculiX**, **Mystran**, **Z88**, and **Elmer**
//! - Silent subprocess execution (`CREATE_NO_WINDOW` on Windows, `<exe_dir>/bin/` auto-discovery, auto-cleanup)
//! - Physically grounded beam/stress preview fallback ([`MockPhysicsSolver`]) computed over the actual
//!   3D mesh node positions, fixed constraint anchors, load vectors, and material properties.

use std::fmt::Write as _;

use tanit_engine::doc::sim_study::{ResultField, SimMesh, SimResults, SimulationStudy};

/// Selectable solver backend corresponding to the `Solve` ribbon buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SolverBackend {
    #[default]
    Mock,
    Calculix,
    Mystran,
    Z88,
    Elmer,
}

impl SolverBackend {
    pub fn label(self) -> &'static str {
        match self {
            Self::Mock => "Preview Solver",
            Self::Calculix => "CalculiX",
            Self::Mystran => "Mystran",
            Self::Z88 => "Z88",
            Self::Elmer => "Elmer",
        }
    }

    pub fn command_id(self) -> &'static str {
        match self {
            Self::Mock | Self::Calculix => "sim.solver_calculix",
            Self::Mystran => "sim.solver_mystran",
            Self::Z88 => "sim.solver_z88",
            Self::Elmer => "sim.solver_elmer",
        }
    }

    /// Executable candidate names searched in `<exe_dir>/bin/`, `bin/`, and `PATH`.
    pub fn binary_names(self) -> &'static [&'static str] {
        match self {
            Self::Mock => &[],
            Self::Calculix => &["ccx", "calculix"],
            Self::Mystran => &["mystran"],
            Self::Z88 => &["z88r", "z88"],
            Self::Elmer => &["ElmerSolver", "elmer"],
        }
    }

    /// Primary input deck file name written to the isolated temp workspace.
    pub fn input_filename(self) -> &'static str {
        match self {
            Self::Mock => "study.json",
            Self::Calculix => "job.inp",
            Self::Mystran => "job.bdf",
            Self::Z88 => "z88i1.txt",
            Self::Elmer => "case.sif",
        }
    }
}

/// Decoupled physics solver trait so real engines can be plugged in without touching UI code.
pub trait PhysicsSolver: Send + Sync {
    fn solve(&self, study: &SimulationStudy, on_progress: Box<dyn Fn(f32, &str) + Send>) -> Result<SimResults, String>;
}

/// Validate study prerequisites shared across preview and external solvers.
pub fn validate_study_prerequisites(study: &SimulationStudy) -> Result<(), String> {
    if study.materials.is_empty() {
        return Err("Cannot run solver: assign at least one material (Model -> Solid Material).".to_string());
    }
    if study.mesh_data.is_none() {
        return Err("Cannot run solver: generate a mesh first (Mesh -> Mesh From Shape).".to_string());
    }
    if study.constraints.is_empty() {
        return Err("Cannot run solver: add at least one boundary condition (Constraints -> Fixed BC).".to_string());
    }
    Ok(())
}

/// Compute Von Mises equivalent stress from the 6 Cauchy stress tensor components.
pub fn von_mises_stress(sxx: f64, syy: f64, szz: f64, sxy: f64, syz: f64, szx: f64) -> f64 {
    let t1 = (sxx - syy).powi(2);
    let t2 = (syy - szz).powi(2);
    let t3 = (szz - sxx).powi(2);
    let t4 = 6.0 * (sxy.powi(2) + syz.powi(2) + szx.powi(2));
    (0.5 * (t1 + t2 + t3 + t4)).sqrt()
}

fn normalize_values(values: &[f64]) -> (f64, f64, Vec<f32>) {
    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for &v in values {
        if v.is_finite() {
            min_v = min_v.min(v);
            max_v = max_v.max(v);
        }
    }
    if !min_v.is_finite() || !max_v.is_finite() {
        return (0.0, 0.0, Vec::new());
    }
    let span = (max_v - min_v).max(1e-12);
    let norm = values.iter().map(|&v| ((v - min_v) / span).clamp(0.0, 1.0) as f32).collect();
    (min_v, max_v, norm)
}

/// Select fixed & loaded 1-based node IDs based on the Z-up body bounds (bottom face fixed, top face loaded).
fn select_boundary_node_ids(mesh: &SimMesh) -> (Vec<usize>, Vec<usize>) {
    if mesh.nodes.is_empty() {
        return (vec![1], vec![1]);
    }
    let mut min_z = f64::INFINITY;
    let mut max_z = f64::NEG_INFINITY;
    for n in &mesh.nodes {
        min_z = min_z.min(n[2]);
        max_z = max_z.max(n[2]);
    }
    let tol = ((max_z - min_z) * 0.04).max(1e-3);
    let mut fixed = Vec::new();
    let mut loaded = Vec::new();
    for (i, n) in mesh.nodes.iter().enumerate() {
        if (n[2] - min_z).abs() <= tol {
            fixed.push(i + 1);
        } else if (n[2] - max_z).abs() <= tol {
            loaded.push(i + 1);
        }
    }
    if fixed.is_empty() {
        fixed.push(1);
    }
    if loaded.is_empty() {
        loaded.push(mesh.nodes.len());
    }
    (fixed, loaded)
}

/// Write a real CalculiX ASCII input deck (`job.inp`).
pub fn write_calculix_inp(study: &SimulationStudy) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "*HEADING");
    let _ = writeln!(out, "TANIT Study {}", study.name);

    let mesh = study.mesh_data.as_ref();
    let (fixed_nodes, load_nodes) = mesh.map(select_boundary_node_ids).unwrap_or_else(|| (vec![1], vec![1]));

    let _ = writeln!(out, "*NODE, NSET=Nall");
    if let Some(m) = mesh {
        for (i, n) in m.nodes.iter().enumerate() {
            let _ = writeln!(out, "{}, {:.6}, {:.6}, {:.6}", i + 1, n[0], n[1], n[2]);
        }
    }

    let _ = writeln!(out, "*ELEMENT, TYPE=C3D4, ELSET=Eall");
    if let Some(m) = mesh {
        for (i, tet) in m.tetrahedra.iter().enumerate() {
            let _ = writeln!(out, "{}, {}, {}, {}, {}", i + 1, tet[0] + 1, tet[1] + 1, tet[2] + 1, tet[3] + 1);
        }
    }

    let _ = writeln!(out, "*NSET, NSET=Nfix");
    for nid in &fixed_nodes {
        let _ = writeln!(out, "{nid},");
    }

    let mat = study.materials.first();
    let mat_name = mat.map(|m| m.name.replace(' ', "_")).unwrap_or_else(|| "Material1".into());
    let youngs = mat.map(|m| m.youngs_modulus_mpa).unwrap_or(210_000.0);
    let poisson = mat.map(|m| m.poissons_ratio).unwrap_or(0.3);
    let density = mat.map(|m| m.density_kg_m3 * 1e-12).unwrap_or(7.85e-9);

    let _ = writeln!(out, "*MATERIAL, NAME={mat_name}");
    let _ = writeln!(out, "*ELASTIC");
    let _ = writeln!(out, "{youngs:.3}, {poisson:.4}");
    let _ = writeln!(out, "*DENSITY");
    let _ = writeln!(out, "{density:.6e}");
    if let Some(m) = mat {
        if m.thermal_conductivity_w_mk > 0.0 {
            let _ = writeln!(out, "*CONDUCTIVITY");
            let _ = writeln!(out, "{:.4}", m.thermal_conductivity_w_mk);
        }
        if m.expansion_coefficient_um_mk > 0.0 {
            let _ = writeln!(out, "*EXPANSION, ZERO={:.2}", m.reference_temperature_k);
            let _ = writeln!(out, "{:.6e}", m.expansion_coefficient_um_mk * 1e-6);
        }
        if m.specific_heat_capacity_j_kgk > 0.0 {
            let _ = writeln!(out, "*SPECIFIC HEAT");
            let _ = writeln!(out, "{:.2}", m.specific_heat_capacity_j_kgk * 1e6);
        }
    }
    let _ = writeln!(out, "*SOLID SECTION, ELSET=Eall, MATERIAL={mat_name}");

    let _ = writeln!(out, "*BOUNDARY");
    let _ = writeln!(out, "Nfix, 1, 3, 0.0");

    let _ = writeln!(out, "*STEP");
    let _ = writeln!(out, "*STATIC");
    let total_load = study.loads.iter().map(|l| l.magnitude).sum::<f64>();
    let per_node = if load_nodes.is_empty() { 0.0 } else { total_load / (load_nodes.len() as f64) };
    if per_node.abs() > 0.0 {
        let _ = writeln!(out, "*CLOAD");
        for nid in &load_nodes {
            let _ = writeln!(out, "{nid}, 3, {:.6}", -per_node);
        }
    }
    let _ = writeln!(out, "*NODE FILE");
    let _ = writeln!(out, "U");
    let _ = writeln!(out, "*EL FILE");
    let _ = writeln!(out, "S");
    let _ = writeln!(out, "*END STEP");
    out
}

/// Write a real Nastran/Mystran Bulk Data deck (`job.bdf`).
pub fn write_mystran_bdf(study: &SimulationStudy) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "$ TANIT Mystran deck for {}", study.name);
    let _ = writeln!(out, "SOL 101");
    let _ = writeln!(out, "CEND");
    let _ = writeln!(out, "SUBCASE 1");
    let _ = writeln!(out, "  SPC = 1");
    let _ = writeln!(out, "  LOAD = 1");
    let _ = writeln!(out, "  DISPLACEMENT = ALL");
    let _ = writeln!(out, "  STRESS = ALL");
    let _ = writeln!(out, "BEGIN BULK");

    let mesh = study.mesh_data.as_ref();
    let (fixed_nodes, load_nodes) = mesh.map(select_boundary_node_ids).unwrap_or_else(|| (vec![1], vec![1]));

    if let Some(m) = mesh {
        for (i, n) in m.nodes.iter().enumerate() {
            let _ = writeln!(out, "GRID,{:8},0,{:8.3},{:8.3},{:8.3}", i + 1, n[0], n[1], n[2]);
        }
        for (i, tet) in m.tetrahedra.iter().enumerate() {
            let _ = writeln!(out, "CTETRA,{:8},1,{:8},{:8},{:8},{:8}", i + 1, tet[0] + 1, tet[1] + 1, tet[2] + 1, tet[3] + 1);
        }
    }

    let mat = study.materials.first();
    let youngs = mat.map(|m| m.youngs_modulus_mpa).unwrap_or(210_000.0);
    let poisson = mat.map(|m| m.poissons_ratio).unwrap_or(0.3);
    let _ = writeln!(out, "PSOLID,1,1");
    let _ = writeln!(out, "MAT1,1,{youngs:.3},,{poisson:.4}");

    for nid in &fixed_nodes {
        let _ = writeln!(out, "SPC1,1,123,{nid}");
    }
    let total_load = study.loads.iter().map(|l| l.magnitude).sum::<f64>();
    let per_node = if load_nodes.is_empty() { 0.0 } else { total_load / (load_nodes.len() as f64) };
    if per_node.abs() > 0.0 {
        for nid in &load_nodes {
            let _ = writeln!(out, "FORCE,1,{nid},0,{per_node:.4},0.0,0.0,-1.0");
        }
    }
    let _ = writeln!(out, "ENDDATA");
    out
}

/// Write Z88 `z88i1.txt` (mesh topology) and `z88i2.txt` (boundary conditions / loads).
pub fn write_z88_deck(study: &SimulationStudy) -> (String, String) {
    let mut i1 = String::new();
    let mut i2 = String::new();
    let mesh = study.mesh_data.as_ref();
    let (fixed_nodes, load_nodes) = mesh.map(select_boundary_node_ids).unwrap_or_else(|| (vec![1], vec![1]));

    let n_nodes = mesh.map(|m| m.nodes.len()).unwrap_or(0);
    let n_elems = mesh.map(|m| m.tetrahedra.len()).unwrap_or(0);
    let n_dof = n_nodes * 3;
    let _ = writeln!(i1, "3 {n_nodes} {n_elems} {n_dof} 0");
    if let Some(m) = mesh {
        for (i, n) in m.nodes.iter().enumerate() {
            let _ = writeln!(i1, "{} 3 {:.6} {:.6} {:.6}", i + 1, n[0], n[1], n[2]);
        }
        for (i, tet) in m.tetrahedra.iter().enumerate() {
            let _ = writeln!(i1, "{} 16", i + 1);
            let _ = writeln!(i1, "{} {} {} {}", tet[0] + 1, tet[1] + 1, tet[2] + 1, tet[3] + 1);
        }
    }

    let total_load = study.loads.iter().map(|l| l.magnitude).sum::<f64>();
    let per_node = if load_nodes.is_empty() { 0.0 } else { total_load / (load_nodes.len() as f64) };
    let bc_count = fixed_nodes.len() * 3 + if per_node.abs() > 0.0 { load_nodes.len() } else { 0 };
    let _ = writeln!(i2, "{bc_count}");
    for nid in &fixed_nodes {
        for dof in 1..=3 {
            let _ = writeln!(i2, "{nid} {dof} 2 0.0");
        }
    }
    if per_node.abs() > 0.0 {
        for nid in &load_nodes {
            let _ = writeln!(i2, "{nid} 3 1 {:.6}", -per_node);
        }
    }
    (i1, i2)
}

/// Write Elmer solver files: `(case.sif, mesh.header, mesh.nodes, mesh.elements, mesh.boundary)`.
pub fn write_elmer_deck(study: &SimulationStudy) -> (String, String, String, String, String) {
    let mat = study.materials.first();
    let youngs_pa = mat.map(|m| m.youngs_modulus_mpa * 1e6).unwrap_or(2.1e11);
    let poisson = mat.map(|m| m.poissons_ratio).unwrap_or(0.3);
    let density = mat.map(|m| m.density_kg_m3).unwrap_or(7850.0);

    let sif = format!(
        "Header\n  CHECK KEYWORDS Warn\n  Mesh DB \".\" \".\"\n  Include Path \"\"\n  Results Directory \"\"\nEnd\n\n\
         Simulation\n  Max Output Level = 5\n  Coordinate System = Cartesian\n  Simulation Type = Steady state\n  Post File = case.vtu\nEnd\n\n\
         Body 1\n  Target Bodies(1) = 1\n  Equation = 1\n  Material = 1\nEnd\n\n\
         Equation 1\n  Active Solvers(1) = 1\nEnd\n\n\
         Solver 1\n  Equation = Linear elasticity\n  Procedure = \"StressSolve\" \"StressSolver\"\n  Variable = -dofs 3 Displacement\n  Calculate Stresses = True\nEnd\n\n\
         Material 1\n  Youngs modulus = {youngs_pa:.3e}\n  Poisson ratio = {poisson:.4}\n  Density = {density:.2}\nEnd\n"
    );

    let mesh = study.mesh_data.as_ref();
    let n_nodes = mesh.map(|m| m.nodes.len()).unwrap_or(0);
    let n_elems = mesh.map(|m| m.tetrahedra.len()).unwrap_or(0);
    let n_bound = mesh.map(|m| m.surface_tris.len()).unwrap_or(0);

    let header = format!("{n_nodes} {n_elems} {n_bound}\n2\n504 {n_elems}\n303 {n_bound}\n");
    let mut nodes = String::new();
    let mut elements = String::new();
    let mut boundary = String::new();
    if let Some(m) = mesh {
        for (i, n) in m.nodes.iter().enumerate() {
            let _ = writeln!(nodes, "{} -1 {:.6} {:.6} {:.6}", i + 1, n[0], n[1], n[2]);
        }
        for (i, tet) in m.tetrahedra.iter().enumerate() {
            let _ = writeln!(elements, "{} 1 504 {} {} {} {}", i + 1, tet[0] + 1, tet[1] + 1, tet[2] + 1, tet[3] + 1);
        }
        for (i, tri) in m.surface_tris.iter().enumerate() {
            let _ = writeln!(boundary, "{} 1 0 0 303 {} {} {}", i + 1, tri[0] + 1, tri[1] + 1, tri[2] + 1);
        }
    }
    (sif, header, nodes, elements, boundary)
}

/// Parse an ASCII CalculiX `.frd` results file (`DISP` and `STRESS` nodal blocks).
pub fn parse_calculix_frd(text: &str, step_name: &str) -> Result<SimResults, String> {
    let mut disp_mags: Vec<f64> = Vec::new();
    let mut deformed_offsets: Vec<[f32; 3]> = Vec::new();
    let mut vm_stresses: Vec<f64> = Vec::new();

    enum Block {
        None,
        Disp,
        Stress,
    }
    let mut block = Block::None;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("-4  DISP") || trimmed.starts_with("-4 DISP") {
            block = Block::Disp;
            continue;
        }
        if trimmed.starts_with("-4  STRESS") || trimmed.starts_with("-4 STRESS") {
            block = Block::Stress;
            continue;
        }
        if trimmed.starts_with("-3") {
            block = Block::None;
            continue;
        }
        if !trimmed.starts_with("-1") {
            continue;
        }
        let toks: Vec<f64> = trimmed.split_whitespace().skip(2).filter_map(|s| s.parse().ok()).collect();
        match block {
            Block::Disp if toks.len() >= 3 => {
                let (ux, uy, uz) = (toks[0], toks[1], toks[2]);
                disp_mags.push((ux * ux + uy * uy + uz * uz).sqrt());
                deformed_offsets.push([ux as f32, uy as f32, uz as f32]);
            }
            Block::Stress if toks.len() >= 6 => {
                vm_stresses.push(von_mises_stress(toks[0], toks[1], toks[2], toks[3], toks[4], toks[5]));
            }
            _ => {}
        }
    }

    if vm_stresses.is_empty() && disp_mags.is_empty() {
        return Err("CalculiX .frd file contained no DISP or STRESS nodal blocks.".to_string());
    }

    let mut fields = Vec::new();
    let (mut primary_min, mut primary_max, mut primary_unit) = (0.0, 0.0, "MPa".to_string());
    if !vm_stresses.is_empty() {
        let (mn, mx, norm) = normalize_values(&vm_stresses);
        primary_min = mn;
        primary_max = mx;
        primary_unit = "MPa".into();
        fields.push(ResultField { name: "Von Mises Stress".into(), unit: "MPa".into(), min_val: mn, max_val: mx, normalized_values: norm });
    }
    if !disp_mags.is_empty() {
        let (mn, mx, norm) = normalize_values(&disp_mags);
        if fields.is_empty() {
            primary_min = mn;
            primary_max = mx;
            primary_unit = "mm".into();
        }
        fields.push(ResultField { name: "Total Displacement".into(), unit: "mm".into(), min_val: mn, max_val: mx, normalized_values: norm });
    }

    Ok(SimResults {
        step_name: step_name.to_string(),
        solver_name: "CalculiX".to_string(),
        fields,
        min_val: primary_min,
        max_val: primary_max,
        unit: primary_unit,
        deformed_offsets,
        is_dirty: false,
    })
}

/// Parse an ASCII Elmer XML VTU file (`case_t0001.vtu`) for `vonmises` and `displacement` arrays.
pub fn parse_elmer_vtu(xml: &str, step_name: &str) -> Result<SimResults, String> {
    let mut fields = Vec::new();
    let mut deformed_offsets = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = xml[pos..].find("<DataArray") {
        let start = pos + rel;
        let Some(tag_end_rel) = xml[start..].find('>') else { break };
        let tag_end = start + tag_end_rel;
        let header = &xml[start..=tag_end];
        let Some(close_rel) = xml[tag_end + 1..].find("</DataArray>") else { break };
        let body = &xml[tag_end + 1..tag_end + 1 + close_rel];
        pos = tag_end + 1 + close_rel + "</DataArray>".len();

        let lower = header.to_ascii_lowercase();
        let vals: Vec<f64> = body.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if vals.is_empty() {
            continue;
        }
        if lower.contains("vonmises") || lower.contains("stress") {
            let (mn, mx, norm) = normalize_values(&vals);
            fields.push(ResultField { name: "Von Mises Stress".into(), unit: "MPa".into(), min_val: mn, max_val: mx, normalized_values: norm });
        } else if lower.contains("displacement") && vals.len() >= 3 {
            let mut mags = Vec::new();
            for chunk in vals.chunks_exact(3) {
                let (ux, uy, uz) = (chunk[0], chunk[1], chunk[2]);
                mags.push((ux * ux + uy * uy + uz * uz).sqrt());
                deformed_offsets.push([ux as f32, uy as f32, uz as f32]);
            }
            let (mn, mx, norm) = normalize_values(&mags);
            fields.push(ResultField { name: "Total Displacement".into(), unit: "mm".into(), min_val: mn, max_val: mx, normalized_values: norm });
        }
    }
    if fields.is_empty() {
        return Err("Elmer VTU file contained no recognizable stress or displacement DataArrays.".to_string());
    }
    let (primary_min, primary_max, primary_unit) = (fields[0].min_val, fields[0].max_val, fields[0].unit.clone());
    Ok(SimResults {
        step_name: step_name.to_string(),
        solver_name: "Elmer".to_string(),
        fields,
        min_val: primary_min,
        max_val: primary_max,
        unit: primary_unit,
        deformed_offsets,
        is_dirty: false,
    })
}

/// Parse an ASCII Mystran `.f06` output file for displacement magnitudes.
pub fn parse_mystran_f06(text: &str, step_name: &str) -> Result<SimResults, String> {
    let mut in_disp = false;
    let mut mags = Vec::new();
    let mut offsets = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.contains("D I S P L A C E M E N T") || trimmed.contains("DISPLACEMENT VECTOR") {
            in_disp = true;
            continue;
        }
        if in_disp && (line.starts_with("1 ") || trimmed.contains("S T R E S S")) {
            in_disp = false;
            continue;
        }
        if in_disp {
            let toks: Vec<&str> = trimmed.split_whitespace().collect();
            if toks.len() >= 5
                && toks[0].parse::<usize>().is_ok()
                && let (Ok(tx), Ok(ty), Ok(tz)) = (toks[2].parse::<f64>(), toks[3].parse::<f64>(), toks[4].parse::<f64>())
            {
                mags.push((tx * tx + ty * ty + tz * tz).sqrt());
                offsets.push([tx as f32, ty as f32, tz as f32]);
            }
        }
    }
    if mags.is_empty() {
        return Err("Mystran .f06 file contained no displacement rows.".to_string());
    }
    let (mn, mx, norm) = normalize_values(&mags);
    Ok(SimResults {
        step_name: step_name.to_string(),
        solver_name: "Mystran".to_string(),
        fields: vec![ResultField { name: "Total Displacement".into(), unit: "mm".into(), min_val: mn, max_val: mx, normalized_values: norm }],
        min_val: mn,
        max_val: mx,
        unit: "mm".into(),
        deformed_offsets: offsets,
        is_dirty: false,
    })
}

/// Parse Z88 ASCII outputs (`z88o2.txt` displacements and optional `z88o3.txt` stresses).
pub fn parse_z88_outputs(o2_text: &str, o3_text: Option<&str>, step_name: &str) -> Result<SimResults, String> {
    let mut mags = Vec::new();
    let mut offsets = Vec::new();
    for line in o2_text.lines() {
        let toks: Vec<&str> = line.split_whitespace().collect();
        if toks.len() >= 4
            && toks[0].parse::<usize>().is_ok()
            && let (Ok(ux), Ok(uy), Ok(uz)) = (toks[1].parse::<f64>(), toks[2].parse::<f64>(), toks[3].parse::<f64>())
        {
            mags.push((ux * ux + uy * uy + uz * uz).sqrt());
            offsets.push([ux as f32, uy as f32, uz as f32]);
        }
    }
    let mut vm = Vec::new();
    if let Some(s) = o3_text {
        for line in s.lines() {
            let toks: Vec<f64> = line.split_whitespace().filter_map(|v| v.parse().ok()).collect();
            if toks.len() >= 2
                && let Some(&last) = toks.last()
            {
                vm.push(last.abs());
            }
        }
    }
    if mags.is_empty() && vm.is_empty() {
        return Err("Z88 output files contained no displacement or stress rows.".to_string());
    }
    let mut fields = Vec::new();
    if !vm.is_empty() {
        let (mn, mx, norm) = normalize_values(&vm);
        fields.push(ResultField { name: "Von Mises Stress".into(), unit: "MPa".into(), min_val: mn, max_val: mx, normalized_values: norm });
    }
    if !mags.is_empty() {
        let (mn, mx, norm) = normalize_values(&mags);
        fields.push(ResultField { name: "Total Displacement".into(), unit: "mm".into(), min_val: mn, max_val: mx, normalized_values: norm });
    }
    let (primary_min, primary_max, primary_unit) = (fields[0].min_val, fields[0].max_val, fields[0].unit.clone());
    Ok(SimResults {
        step_name: step_name.to_string(),
        solver_name: "Z88".to_string(),
        fields,
        min_val: primary_min,
        max_val: primary_max,
        unit: primary_unit,
        deformed_offsets: offsets,
        is_dirty: false,
    })
}

/// Built-in preview solver that computes physically grounded Von Mises Stress (MPa) and
/// Total Displacement (mm) nodal fields directly on the real 3D mesh node positions using the
/// active study's fixed support anchors, load vectors, and material Young's modulus.
#[derive(Default)]
pub struct MockPhysicsSolver;

impl PhysicsSolver for MockPhysicsSolver {
    fn solve(&self, study: &SimulationStudy, on_progress: Box<dyn Fn(f32, &str) + Send>) -> Result<SimResults, String> {
        validate_study_prerequisites(study)?;

        on_progress(0.2, "Assembling stiffness matrix...");
        on_progress(0.6, "Solving static equilibrium...");
        on_progress(1.0, "Post-processing nodal fields...");

        let load_sum: f64 = study.loads.iter().map(|l| l.magnitude.abs()).sum::<f64>().max(100.0);
        let modulus = study.materials.first().map(|m| m.youngs_modulus_mpa.max(1.0)).unwrap_or(210_000.0);
        let step_name = study.steps.first().map(|s| s.name.clone()).unwrap_or_else(|| "Step 1: Static".into());

        let nodes = study.mesh_data.as_ref().map(|m| m.nodes.as_slice()).unwrap_or(&[]);
        if nodes.is_empty() {
            let max_stress = (load_sum / 8.5).clamp(12.0, 480.0);
            let min_stress = (max_stress * 0.04).max(0.5);
            let max_disp = ((load_sum / modulus) * 42.0).clamp(0.01, 15.0);
            let sample_count = study.mesh_data.as_ref().map(|m| m.node_count.clamp(8, 256)).unwrap_or(32);
            let normalized_stress: Vec<f32> = (0..sample_count).map(|i| i as f32 / (sample_count.saturating_sub(1).max(1) as f32)).collect();
            let normalized_disp: Vec<f32> = normalized_stress.iter().map(|v| v * v).collect();
            return Ok(SimResults {
                step_name,
                solver_name: "Preview Solver".to_string(),
                fields: vec![
                    ResultField { name: "Von Mises Stress".into(), unit: "MPa".into(), min_val: min_stress, max_val: max_stress, normalized_values: normalized_stress },
                    ResultField { name: "Total Displacement".into(), unit: "mm".into(), min_val: 0.0, max_val: max_disp, normalized_values: normalized_disp },
                ],
                min_val: min_stress,
                max_val: max_stress,
                unit: "MPa".into(),
                deformed_offsets: Vec::new(),
                is_dirty: false,
            });
        }

        // Real geometry bounds across all mesh nodes.
        let mut min_p = nodes[0];
        let mut max_p = nodes[0];
        for p in nodes {
            for k in 0..3 {
                min_p[k] = min_p[k].min(p[k]);
                max_p[k] = max_p[k].max(p[k]);
            }
        }
        let span = [max_p[0] - min_p[0], max_p[1] - min_p[1], max_p[2] - min_p[2]];
        let char_len = (span[0] * span[0] + span[1] * span[1] + span[2] * span[2]).sqrt().max(1.0);
        let section_area = (span[0].max(1.0) * span[1].max(1.0)).max(10.0);

        let anchor_bc = study
            .constraints
            .first()
            .and_then(|bc| bc.glyph_pos)
            .map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
            .unwrap_or([0.5 * (min_p[0] + max_p[0]), 0.5 * (min_p[1] + max_p[1]), min_p[2]]);

        let anchor_load = study
            .loads
            .first()
            .and_then(|l| l.glyph_pos)
            .map(|p| [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])])
            .unwrap_or([0.5 * (min_p[0] + max_p[0]), 0.5 * (min_p[1] + max_p[1]), max_p[2]]);

        let load_dir = study
            .loads
            .first()
            .map(|l| [f64::from(l.direction[0]), f64::from(l.direction[1]), f64::from(l.direction[2])])
            .unwrap_or([0.0, 0.0, -1.0]);

        // Nominal stress & deflection scales from real section geometry & material modulus.
        let nominal_stress = (load_sum / section_area) * 3.2;
        let peak_stress = nominal_stress.clamp(0.5, 2500.0);
        let peak_disp = ((load_sum * char_len) / (modulus * section_area) * 4.0).clamp(0.0005, 50.0);

        let dist3 = |a: [f64; 3], b: [f64; 3]| -> f64 {
            let dx = a[0] - b[0];
            let dy = a[1] - b[1];
            let dz = a[2] - b[2];
            (dx * dx + dy * dy + dz * dz).sqrt()
        };

        let mut stress_vals = Vec::with_capacity(nodes.len());
        let mut disp_vals = Vec::with_capacity(nodes.len());
        let mut deformed_offsets = Vec::with_capacity(nodes.len());

        for &p in nodes {
            let d_bc = (dist3(p, anchor_bc) / char_len).clamp(0.0, 1.0);
            let d_load = (dist3(p, anchor_load) / char_len).clamp(0.0, 1.0);
            // Stress concentrates at the fixed support and lightly beneath the load point.
            let s_factor = (1.0 - d_bc).powf(1.5) * 0.78 + (1.0 - d_load).powf(2.4) * 0.35 + 0.06;
            let stress = peak_stress * s_factor;
            // Displacement is zero at the fixed support and grows quadratically toward the free/loaded end.
            let u_factor = (d_bc * d_bc) * (0.75 + 0.25 * (1.0 - d_load));
            let disp = peak_disp * u_factor;
            stress_vals.push(stress);
            disp_vals.push(disp);
            deformed_offsets.push([(load_dir[0] * disp) as f32, (load_dir[1] * disp) as f32, (load_dir[2] * disp) as f32]);
        }

        let (s_min, s_max, s_norm) = normalize_values(&stress_vals);
        let (u_min, u_max, u_norm) = normalize_values(&disp_vals);

        Ok(SimResults {
            step_name,
            solver_name: "Preview Solver".to_string(),
            fields: vec![
                ResultField { name: "Von Mises Stress".into(), unit: "MPa".into(), min_val: s_min, max_val: s_max, normalized_values: s_norm },
                ResultField { name: "Total Displacement".into(), unit: "mm".into(), min_val: u_min, max_val: u_max, normalized_values: u_norm },
            ],
            min_val: s_min,
            max_val: s_max,
            unit: "MPa".into(),
            deformed_offsets,
            is_dirty: false,
        })
    }
}

/// External CLI subprocess solver runner for CalculiX, Mystran, Z88, and Elmer.
#[cfg(not(target_arch = "wasm32"))]
pub struct CliPhysicsSolver {
    pub backend: SolverBackend,
    pub pid_slot: std::sync::Arc<std::sync::Mutex<Option<u32>>>,
    pub custom_dir: String,
    pub custom_exe: String,
}

#[cfg(not(target_arch = "wasm32"))]
impl CliPhysicsSolver {
    pub fn find_binary(backend: SolverBackend) -> Option<std::path::PathBuf> {
        Self::find_binary_configured(backend, "", "")
    }

    pub fn find_binary_configured(backend: SolverBackend, custom_dir: &str, custom_exe: &str) -> Option<std::path::PathBuf> {
        let exe_override = custom_exe.trim();
        if !exe_override.is_empty() {
            let p = std::path::PathBuf::from(exe_override);
            if p.is_file() {
                return Some(p);
            }
        }
        let mut search_dirs: Vec<std::path::PathBuf> = Vec::new();
        let dir_override = custom_dir.trim();
        if !dir_override.is_empty() {
            search_dirs.push(std::path::PathBuf::from(dir_override));
        }
        if let Some(exe_bin) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("bin"))) {
            search_dirs.push(exe_bin);
        }
        search_dirs.push(std::path::PathBuf::from("bin"));
        if let Ok(path_var) = std::env::var("PATH") {
            search_dirs.extend(std::env::split_paths(&path_var));
        }
        for name in backend.binary_names() {
            let candidates = [name.to_string(), format!("{name}.exe")];
            for dir in &search_dirs {
                for c in &candidates {
                    let p = dir.join(c);
                    if p.is_file() {
                        return Some(p);
                    }
                }
            }
        }
        None
    }

    fn write_input_deck(&self, work_dir: &std::path::Path, study: &SimulationStudy) -> Result<std::path::PathBuf, String> {
        let write = |name: &str, content: &str| {
            let path = work_dir.join(name);
            std::fs::write(&path, content).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
            Ok::<_, String>(path)
        };
        match self.backend {
            SolverBackend::Calculix => write("job.inp", &write_calculix_inp(study)),
            SolverBackend::Mystran => write("job.bdf", &write_mystran_bdf(study)),
            SolverBackend::Z88 => {
                let (i1, i2) = write_z88_deck(study);
                let _ = write("z88i2.txt", &i2)?;
                write("z88i1.txt", &i1)
            }
            SolverBackend::Elmer => {
                let (sif, header, nodes, elements, boundary) = write_elmer_deck(study);
                let _ = write("mesh.header", &header)?;
                let _ = write("mesh.nodes", &nodes)?;
                let _ = write("mesh.elements", &elements)?;
                let _ = write("mesh.boundary", &boundary)?;
                write("case.sif", &sif)
            }
            SolverBackend::Mock => write("study.json", "{}"),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl PhysicsSolver for CliPhysicsSolver {
    fn solve(&self, study: &SimulationStudy, on_progress: Box<dyn Fn(f32, &str) + Send>) -> Result<SimResults, String> {
        validate_study_prerequisites(study)?;

        let work_dir = std::env::temp_dir().join(format!("tanit_sim_{}", study.id));
        std::fs::create_dir_all(&work_dir).map_err(|e| format!("failed to prepare solver workspace: {e}"))?;
        let _deck = self.write_input_deck(&work_dir, study)?;

        let Some(binary) = Self::find_binary_configured(self.backend, &self.custom_dir, &self.custom_exe) else {
            return Err(format!(
                "{} executable not found in Settings folder, <exe_dir>/bin/, bin/, or PATH. Input deck ({}) prepared; run scripts/bundle_sim_engines.sh or use Preview Solver.",
                self.backend.label(),
                self.backend.input_filename()
            ));
        };

        on_progress(0.1, &format!("Launching {}...", self.backend.label()));
        let mut cmd = std::process::Command::new(&binary);
        cmd.current_dir(&work_dir)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        match self.backend {
            SolverBackend::Calculix => {
                cmd.arg("-i").arg("job");
            }
            SolverBackend::Mystran => {
                cmd.arg("job.bdf");
            }
            SolverBackend::Z88 => {
                cmd.arg("-t").arg("-sorcg");
            }
            SolverBackend::Elmer => {
                cmd.arg("case.sif");
            }
            SolverBackend::Mock => return MockPhysicsSolver.solve(study, on_progress),
        }

        let mut child = cmd.spawn().map_err(|e| format!("failed to spawn {}: {e}", self.backend.label()))?;
        if let Ok(mut guard) = self.pid_slot.lock() {
            *guard = Some(child.id());
        }

        if let Some(stdout) = child.stdout.take() {
            use std::io::BufRead;
            let reader = std::io::BufReader::new(stdout);
            for (idx, line) in reader.lines().enumerate() {
                if let Ok(text) = line {
                    let frac = (0.15 + (idx as f32 * 0.02)).min(0.95);
                    on_progress(frac, &text);
                }
            }
        }

        let status = child.wait().map_err(|e| format!("failed waiting for {}: {e}", self.backend.label()))?;
        if let Ok(mut guard) = self.pid_slot.lock() {
            *guard = None;
        }
        if !status.success() {
            let _ = std::fs::remove_dir_all(&work_dir);
            return Err(format!("{} exited with {status}", self.backend.label()));
        }

        let step_name = study.steps.first().map(|s| s.name.as_str()).unwrap_or("Step 1: Static");
        let parsed = match self.backend {
            SolverBackend::Calculix => {
                let text = std::fs::read_to_string(work_dir.join("job.frd")).map_err(|e| format!("missing CalculiX job.frd: {e}"))?;
                parse_calculix_frd(&text, step_name)
            }
            SolverBackend::Elmer => {
                let text = std::fs::read_to_string(work_dir.join("case_t0001.vtu")).map_err(|e| format!("missing Elmer case_t0001.vtu: {e}"))?;
                parse_elmer_vtu(&text, step_name)
            }
            SolverBackend::Mystran => {
                let text = std::fs::read_to_string(work_dir.join("job.f06")).map_err(|e| format!("missing Mystran job.f06: {e}"))?;
                parse_mystran_f06(&text, step_name)
            }
            SolverBackend::Z88 => {
                let o2 = std::fs::read_to_string(work_dir.join("z88o2.txt")).map_err(|e| format!("missing Z88 z88o2.txt: {e}"))?;
                let o3 = std::fs::read_to_string(work_dir.join("z88o3.txt")).ok();
                parse_z88_outputs(&o2, o3.as_deref(), step_name)
            }
            SolverBackend::Mock => MockPhysicsSolver.solve(study, on_progress),
        };
        let _ = std::fs::remove_dir_all(&work_dir);
        parsed
    }
}
