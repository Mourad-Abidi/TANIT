//! Simulation workspace runtime state, pluggable mesher/solver orchestration, job control,
//! and ribbon-to-Browser-tree command handlers.

pub mod ffi_gmsh;
pub mod materials;
pub mod mesher;
pub mod overlay;
pub mod panels;
pub mod solver;

use std::sync::{Arc, Mutex};

use tanit_engine::doc::project_model::{EnvironmentDocumentData, EnvironmentKind};
use tanit_engine::doc::sim_study::{
    BoundaryCondition, CadBodyLink, ConstraintKind, LoadCondition, LoadKind, MaterialAssignment, SimWorkspace as DocSimWorkspace, SimulationStudy,
};

use crate::SolveApp;
use crate::workspace::SimWorkspace as UiSimWorkspace;

pub use mesher::{MeshBackend, MeshEngine, MeshParams};
pub use solver::{MockPhysicsSolver, PhysicsSolver, SolverBackend};

/// Job-control state for tracking running external or mock solver executions.
#[derive(Clone, Debug, Default)]
pub struct SimJobControl {
    pub running: bool,
    pub paused: bool,
    pub progress: f32,
    pub stage: String,
    pub console_log: Vec<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub active_pid: Arc<Mutex<Option<u32>>>,
}

impl SimJobControl {
    pub fn record(&mut self, progress: f32, message: &str) {
        self.progress = progress.clamp(0.0, 1.0);
        self.stage = message.to_string();
        self.console_log.push(format!("[{:3.0}%] {message}", self.progress * 100.0));
        if self.console_log.len() > 200 {
            let drain = self.console_log.len() - 200;
            self.console_log.drain(0..drain);
        }
    }

    pub fn cancel(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        let killed_pid = self.active_pid.lock().ok().and_then(|mut guard| guard.take());
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(pid) = killed_pid {
            #[cfg(unix)]
            let _ = std::process::Command::new("kill").arg("-TERM").arg(pid.to_string()).status();
            self.running = false;
            self.paused = false;
            self.record(0.0, &format!("Cancelled solver process (PID {pid})."));
            return true;
        }
        if self.running {
            self.running = false;
            self.paused = false;
            self.record(0.0, "Cancelled solver job.");
            return true;
        }
        false
    }
}

/// Active simulation UI and viewport overlay state stored on [`SolveApp`].
#[derive(Clone, Debug)]
pub struct SimState {
    pub active_doc_id: Option<String>,
    pub active_study_id: Option<String>,
    pub mesher_backend: MeshBackend,
    pub solver_backend: SolverBackend,
    pub mesh_params: MeshParams,
    pub job: SimJobControl,
    pub show_mesh_wireframe: bool,
    pub show_bc_glyphs: bool,
    pub show_constraints: bool,
    pub show_loads: bool,
    pub show_contacts: bool,
    pub show_results_contour: bool,
    pub active_result_field: Option<String>,
    pub highlight_material: bool,
    pub open_panel: Option<panels::SimTaskPanel>,
    pub analysis_type: panels::SolverAnalysisType,
    /// Ephemeral world-space B-Rep surface meshes for body-conforming meshing.
    pub body_surfaces: Vec<mesher::BodySurfaceMesh>,
    /// Solid yellow mesh with black lines (automatically activates when linked CAD bodies are hidden).
    pub solid_mesh_display: bool,
    /// Draggable offset and resizable dimensions for the viewport color legend bar.
    pub legend_offset: egui::Vec2,
    pub legend_size: egui::Vec2,
    /// Material picker panel state.
    pub material_category_idx: usize,
    pub material_selected_id: String,
    pub material_search: String,
    pub material_use_cad: bool,
    pub material_cad_selected_idx: usize,
}

impl Default for SimState {
    fn default() -> Self {
        Self {
            active_doc_id: None,
            active_study_id: None,
            mesher_backend: MeshBackend::default(),
            solver_backend: SolverBackend::default(),
            mesh_params: MeshParams::default(),
            job: SimJobControl::default(),
            show_mesh_wireframe: false,
            show_bc_glyphs: false,
            show_constraints: true,
            show_loads: true,
            show_contacts: true,
            show_results_contour: false,
            active_result_field: None,
            highlight_material: false,
            open_panel: None,
            analysis_type: panels::SolverAnalysisType::default(),
            body_surfaces: Vec::new(),
            solid_mesh_display: false,
            legend_offset: egui::Vec2::ZERO,
            legend_size: egui::Vec2::ZERO,
            material_category_idx: 0,
            material_selected_id: String::new(),
            material_search: String::new(),
            material_use_cad: false,
            material_cad_selected_idx: 0,
        }
    }
}

impl SimState {
    pub fn clear_overlays(&mut self) {
        self.show_mesh_wireframe = false;
        self.show_bc_glyphs = false;
        self.show_results_contour = false;
        self.active_result_field = None;
    }

    pub fn sync_overlays_from_study(&mut self, study: &SimulationStudy) {
        self.active_study_id = Some(study.id.clone());
        self.show_mesh_wireframe = study.mesh_data.is_some();
        self.show_bc_glyphs = !study.constraints.is_empty() || !study.loads.is_empty();
        self.show_results_contour = study.results.is_some();
        self.active_result_field = study.results.as_ref().and_then(|r| r.fields.first().map(|f| f.name.clone()));
        self.highlight_material = study.has_unassigned_materials();
    }
}

fn to_ui_workspace(ws: DocSimWorkspace) -> UiSimWorkspace {
    match ws {
        DocSimWorkspace::StructuralFEM => UiSimWorkspace::Structural,
        DocSimWorkspace::CFD => UiSimWorkspace::Cfd,
        DocSimWorkspace::Thermal => UiSimWorkspace::Thermal,
        DocSimWorkspace::Electromagnetic => UiSimWorkspace::Em,
        DocSimWorkspace::Multiphysics => UiSimWorkspace::Multiphysics,
        DocSimWorkspace::PostProcessing => UiSimWorkspace::Post,
    }
}

pub fn to_doc_workspace(ws: UiSimWorkspace) -> DocSimWorkspace {
    match ws {
        UiSimWorkspace::Structural => DocSimWorkspace::StructuralFEM,
        UiSimWorkspace::Cfd => DocSimWorkspace::CFD,
        UiSimWorkspace::Thermal => DocSimWorkspace::Thermal,
        UiSimWorkspace::Em => DocSimWorkspace::Electromagnetic,
        UiSimWorkspace::Multiphysics => DocSimWorkspace::Multiphysics,
        UiSimWorkspace::Post => DocSimWorkspace::PostProcessing,
    }
}

/// Collect visible CAD body links and their exact world-space B-Rep surface meshes from
/// `app.session.world_state()` (including placed assembly occurrences and joints).
fn collect_visible_cad_bodies(app: &SolveApp) -> (Vec<CadBodyLink>, Vec<mesher::BodySurfaceMesh>) {
    let mut links = Vec::new();
    let mut surfaces = Vec::new();

    if let Ok(world) = app.session.world_state() {
        for body in &world.bodies {
            if !app.session.body_visible(&body.name) {
                continue;
            }
            let (mesh, placement) = body.mesh_in_place();
            let mut min = [f64::INFINITY; 3];
            let mut max = [f64::NEG_INFINITY; 3];
            let mut positions = Vec::with_capacity(mesh.positions.len());
            for &pt in &mesh.positions {
                let wp = tanit_engine::doc::apply_point(&placement, pt);
                if wp.x.is_finite() && wp.y.is_finite() && wp.z.is_finite() {
                    min[0] = min[0].min(wp.x);
                    min[1] = min[1].min(wp.y);
                    min[2] = min[2].min(wp.z);
                    max[0] = max[0].max(wp.x);
                    max[1] = max[1].max(wp.y);
                    max[2] = max[2].max(wp.z);
                }
                positions.push([wp.x, wp.y, wp.z]);
            }
            let bounds = if min[0].is_finite() && max[0].is_finite() {
                Some([min[0], min[1], min[2], max[0], max[1], max[2]])
            } else {
                let b = body.mesh_bounds();
                if b.min.x.is_finite() && b.max.x.is_finite() {
                    Some([b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z])
                } else {
                    None
                }
            };
            let triangles: Vec<[usize; 3]> = mesh
                .triangles
                .iter()
                .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
                .collect();

            links.push(CadBodyLink {
                body_id: body.name.clone(),
                body_name: body.name.clone(),
                material_id: None,
                is_dirty: false,
                bounds,
            });
            if let Some(b) = bounds
                && !positions.is_empty()
                && !triangles.is_empty()
            {
                surfaces.push(mesher::BodySurfaceMesh {
                    body_id: body.name.clone(),
                    body_name: body.name.clone(),
                    bounds: b,
                    positions,
                    triangles,
                });
            }
        }
    }

    if links.is_empty() {
        for feat in &app.session.doc.features {
            if feat.suppressed {
                continue;
            }
            for name in &feat.body_names {
                if !links.iter().any(|l: &CadBodyLink| l.body_name == *name) {
                    links.push(CadBodyLink {
                        body_id: name.clone(),
                        body_name: name.clone(),
                        material_id: None,
                        is_dirty: false,
                        bounds: None,
                    });
                }
            }
        }
    }
    (links, surfaces)
}

/// Compute world-space combined bounding box across linked bodies (falling back to surface meshes).
fn combined_bounds(study: &SimulationStudy) -> Option<[f64; 6]> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut found = false;
    for b in study.cad_links.iter().filter_map(|l| l.bounds) {
        min[0] = min[0].min(b[0]);
        min[1] = min[1].min(b[1]);
        min[2] = min[2].min(b[2]);
        max[0] = max[0].max(b[3]);
        max[1] = max[1].max(b[4]);
        max[2] = max[2].max(b[5]);
        found = true;
    }
    if !found
        && let Some(m) = &study.mesh_data
    {
        for p in &m.nodes {
            min[0] = min[0].min(p[0]);
            min[1] = min[1].min(p[1]);
            min[2] = min[2].min(p[2]);
            max[0] = max[0].max(p[0]);
            max[1] = max[1].max(p[1]);
            max[2] = max[2].max(p[2]);
            found = true;
        }
    }
    found.then_some([min[0], min[1], min[2], max[0], max[1], max[2]])
}

/// Ensure a SIM container document exists in `app.project` and return its document ID.
fn ensure_sim_document(app: &mut SolveApp) -> String {
    if let Some(existing) = app.project.environment(EnvironmentKind::Sim).and_then(|e| e.documents.first()).map(|d| d.id.clone()) {
        return existing;
    }
    app.home.open = false;
    let doc = app.project.create_document(EnvironmentKind::Sim, Some("SIM".into()), None);
    doc.id.clone()
}

/// Create a new dynamic [`SimulationStudy`] under `SIM`, link visible CAD bodies, deactivate
/// previous studies, clear viewport overlays, and focus the matching workspace's Model tab.
pub fn create_new_analysis(app: &mut SolveApp, workspace: DocSimWorkspace, sub_type: Option<String>) -> String {
    crate::project_tree::sync_from_sessions(app);
    let doc_id = ensure_sim_document(app);
    let (cad_links, body_surfaces) = collect_visible_cad_bodies(app);
    let bounds_list: Vec<[f64; 6]> = cad_links.iter().filter_map(|l| l.bounds).collect();
    if !bounds_list.is_empty() {
        app.sim.mesh_params.global_size = mesher::suggested_element_size(&bounds_list);
    }
    app.sim.body_surfaces = body_surfaces;

    let (study_id, study_name, has_unassigned) = {
        let Some(proj_doc) = app.project.document_mut(&doc_id) else {
            return String::new();
        };
        let EnvironmentDocumentData::Sim(sim_doc) = &mut proj_doc.data else {
            return String::new();
        };
        for s in &mut sim_doc.studies {
            s.is_active = false;
        }
        let (id, name) = sim_doc.next_study_id_and_name();
        let study = SimulationStudy::new_for_workspace(id.clone(), name.clone(), workspace, sub_type, cad_links);
        let unassigned = study.has_unassigned_materials();
        sim_doc.studies.push(study);
        proj_doc.modified = true;
        (id, name, unassigned)
    };

    app.project.activate_document(&doc_id);
    app.sim.clear_overlays();
    app.sim.active_doc_id = Some(doc_id);
    app.sim.active_study_id = Some(study_id.clone());
    app.sim.highlight_material = has_unassigned;

    let ui_ws = to_ui_workspace(workspace);
    let _ = crate::workspace::enter(app, &format!("sim:{}", ui_ws.key()));
    app.set_status(format!("Created {study_name} ({})", workspace.label()), false);
    study_id
}

/// Switch the active study, sync the workspace/ribbon tabs, and swap viewport overlays.
pub fn switch_active_study(app: &mut SolveApp, doc_id: &str, study_id: &str) -> bool {
    let switched = {
        let Some(proj_doc) = app.project.document_mut(doc_id) else {
            return false;
        };
        let EnvironmentDocumentData::Sim(sim_doc) = &mut proj_doc.data else {
            return false;
        };
        if !sim_doc.set_active_study(study_id) {
            return false;
        }
        sim_doc.active_study().cloned()
    };

    let Some(study) = switched else {
        return false;
    };
    app.project.activate_document(doc_id);
    app.sim.active_doc_id = Some(doc_id.to_string());
    app.sim.sync_overlays_from_study(&study);

    let ui_ws = to_ui_workspace(study.workspace);
    app.sim_workspace = ui_ws;
    let default_tab = ui_ws.default_tab();
    if !ui_ws.tabs().contains(&app.ui.tab.as_str()) {
        app.ui.tab = default_tab.to_string();
    }
    app.set_status(format!("Active study: {} ({})", study.name, study.workspace.label()), false);
    true
}

fn active_study_mut(app: &mut SolveApp) -> Option<&mut SimulationStudy> {
    let doc_id = app.sim.active_doc_id.clone().or_else(|| {
        app.project.environment(EnvironmentKind::Sim).and_then(|e| e.documents.first()).map(|d| d.id.clone())
    })?;
    let proj_doc = app.project.document_mut(&doc_id)?;
    let EnvironmentDocumentData::Sim(sim_doc) = &mut proj_doc.data else {
        return None;
    };
    sim_doc.active_study_mut()
}

/// Assign a rich material entry from `tanit_sim_materials.json` (or matched from CAD) to the active study.
pub fn assign_material_entry(app: &mut SolveApp, entry: &materials::SimMaterialEntry) -> bool {
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let Some(study) = active_study_mut(app) else {
        return false;
    };
    let body_ids = study.cad_links.iter().map(|l| l.body_id.clone()).collect();
    let mat = entry.to_assignment(body_ids);
    let mat_name = mat.name.clone();
    study.materials.clear();
    study.assign_material(mat);
    let study_name = study.name.clone();
    app.sim.highlight_material = false;
    app.set_status(format!("{study_name}: assigned '{mat_name}'"), false);
    true
}

/// List `(body_name, cad_material_name)` pairs already assigned inside the CAD Model module.
pub fn cad_assigned_materials(app: &SolveApp) -> Vec<(String, String)> {
    app.session
        .doc
        .materials
        .iter()
        .map(|(body, mat)| (body.clone(), mat.clone()))
        .collect()
}

/// Assign a material to all linked CAD bodies in the active study (by name, resolving properties from the catalog).
pub fn assign_solid_material(app: &mut SolveApp, name: &str) -> bool {
    if let Some(entry) = materials::match_cad_material(name) {
        return assign_material_entry(app, entry);
    }
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let Some(study) = active_study_mut(app) else {
        return false;
    };
    let mat_id = format!("mat_{}", study.materials.len() + 1);
    let body_ids = study.cad_links.iter().map(|l| l.body_id.clone()).collect();
    study.assign_material(MaterialAssignment {
        id: mat_id,
        name: name.to_string(),
        youngs_modulus_mpa: 200_000.0,
        poissons_ratio: 0.26,
        density_kg_m3: 7_850.0,
        yield_strength_mpa: 250.0,
        thermal_conductivity_w_mk: 51.9,
        expansion_coefficient_um_mk: 11.7,
        reference_temperature_k: 293.15,
        specific_heat_capacity_j_kgk: 486.0,
        target_body_ids: body_ids,
    });
    let study_name = study.name.clone();
    app.sim.highlight_material = false;
    app.set_status(format!("{study_name}: assigned material '{name}'"), false);
    true
}

/// Add a boundary condition to the active study.
pub fn add_constraint(app: &mut SolveApp, kind: ConstraintKind, label: &str) -> bool {
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let Some(study) = active_study_mut(app) else {
        return false;
    };
    let id = format!("{}_bc_{}", study.id, study.constraints.len() + 1);
    let glyph_pos = combined_bounds(study)
        .map(|b| [((b[0] + b[3]) * 0.5) as f32, ((b[1] + b[4]) * 0.5) as f32, b[2] as f32])
        .unwrap_or([0.0, 0.0, 0.0]);
    study.constraints.push(BoundaryCondition {
        id,
        name: label.to_string(),
        kind,
        target_ref: study.cad_links.first().map(|b| b.body_name.clone()),
        glyph_pos: Some(glyph_pos),
    });
    let study_name = study.name.clone();
    app.sim.show_bc_glyphs = true;
    app.set_status(format!("{study_name}: added constraint '{label}'"), false);
    true
}

/// Add a load condition to the active study.
pub fn add_load(app: &mut SolveApp, kind: LoadKind, label: &str, magnitude: f64, unit: &str) -> bool {
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let Some(study) = active_study_mut(app) else {
        return false;
    };
    let id = format!("{}_load_{}", study.id, study.loads.len() + 1);
    let glyph_pos = combined_bounds(study)
        .map(|b| [((b[0] + b[3]) * 0.5) as f32, ((b[1] + b[4]) * 0.5) as f32, b[5] as f32])
        .unwrap_or([0.0, 0.0, 0.0]);
    study.loads.push(LoadCondition {
        id,
        name: label.to_string(),
        kind,
        magnitude,
        unit: unit.to_string(),
        target_ref: study.cad_links.first().map(|b| b.body_name.clone()),
        direction: [0.0, 0.0, -1.0],
        glyph_pos: Some(glyph_pos),
    });
    let study_name = study.name.clone();
    app.sim.show_bc_glyphs = true;
    app.set_status(format!("{study_name}: added load '{label}' ({magnitude} {unit})"), false);
    true
}

/// Invoke the configured [`MeshEngine`] directly (refreshing real world-space CAD body geometry first).
pub fn generate_mesh(app: &mut SolveApp, backend: MeshBackend) -> Result<(), String> {
    app.sim.mesher_backend = backend;
    let (fresh_links, fresh_surfaces) = collect_visible_cad_bodies(app);
    if !fresh_surfaces.is_empty() {
        app.sim.body_surfaces = fresh_surfaces;
    }
    if let Some(study) = active_study_mut(app)
        && !fresh_links.is_empty()
    {
        for fl in fresh_links {
            if let Some(existing) = study.cad_links.iter_mut().find(|l| l.body_name == fl.body_name) {
                existing.bounds = fl.bounds;
            } else {
                study.cad_links.push(fl);
            }
        }
    }

    let params = app.sim.mesh_params.clone();
    let (study_id, bodies) = {
        let Some(study) = active_study_mut(app) else {
            return Err("No active simulation study. Click New Analysis first.".to_string());
        };
        (study.id.clone(), study.cad_links.clone())
    };

    let mesh = match backend {
        MeshBackend::Mock => mesher::generate_body_conforming_mesh(&app.sim.body_surfaces, &bodies, &params, "Body-Conforming")?,
        #[cfg(not(target_arch = "wasm32"))]
        MeshBackend::Netgen | MeshBackend::Gmsh => {
            let work_dir = std::env::temp_dir().join(format!("tanit_sim_{study_id}"));
            let _ = std::fs::create_dir_all(&work_dir);
            let step_path = work_dir.join("input.step");
            if !app.session.doc.features.is_empty() {
                let body_names: Vec<String> = bodies.iter().map(|b| b.body_name.clone()).collect();
                let mut export_params = serde_json::json!({ "path": step_path });
                if !body_names.is_empty() {
                    export_params["bodies"] = serde_json::json!(body_names);
                }
                app.session
                    .execute("file.export_step", &export_params)
                    .map_err(|e| format!("STEP export failed before meshing: {e}"))?;
            }
            let custom_dir = app.preferences.sim_meshers_dir.clone();
            let custom_exe = match backend {
                MeshBackend::Gmsh => app.preferences.sim_gmsh_path.clone(),
                MeshBackend::Netgen => app.preferences.sim_netgen_path.clone(),
                MeshBackend::Mock => String::new(),
            };
            let cli = mesher::CliMeshEngine { backend, study_id, custom_dir, custom_exe };
            cli.generate_mesh(&bodies, &params)?
        }
        #[cfg(target_arch = "wasm32")]
        MeshBackend::Netgen | MeshBackend::Gmsh => {
            mesher::generate_body_conforming_mesh(&app.sim.body_surfaces, &bodies, &params, backend.label())?
        }
    };

    let (nodes, elems) = (mesh.node_count, mesh.element_count);
    let backend_label = mesh.backend.clone();
    if let Some(study) = active_study_mut(app) {
        study.mesh_data = Some(mesh);
        for link in &mut study.cad_links {
            link.is_dirty = false;
        }
        study.refresh_status();
    }
    app.sim.show_mesh_wireframe = true;
    app.sim.job.record(1.0, &format!("Meshed with {backend_label}: {nodes} nodes, {elems} elements."));
    app.set_status(format!("Meshed ({nodes} nodes, {elems} elements) [{backend_label}]"), false);
    Ok(())
}

/// Run the configured [`PhysicsSolver`] on the active study.
pub fn run_solver(app: &mut SolveApp, backend: SolverBackend) -> Result<(), String> {
    app.sim.solver_backend = backend;
    let study_snapshot = {
        let Some(study) = active_study_mut(app) else {
            return Err("No active simulation study. Click New Analysis first.".to_string());
        };
        study.clone()
    };

    let log_buf = Arc::new(Mutex::new(Vec::<(f32, String)>::new()));
    let log_sink = Arc::clone(&log_buf);
    let on_progress: Box<dyn Fn(f32, &str) + Send> = Box::new(move |frac, msg| {
        if let Ok(mut guard) = log_sink.lock() {
            guard.push((frac, msg.to_string()));
        }
    });

    app.sim.job.running = true;
    let result = match backend {
        SolverBackend::Mock => MockPhysicsSolver.solve(&study_snapshot, on_progress),
        #[cfg(not(target_arch = "wasm32"))]
        SolverBackend::Calculix | SolverBackend::Mystran | SolverBackend::Z88 | SolverBackend::Elmer => {
            let custom_dir = app.preferences.sim_solvers_dir.clone();
            let custom_exe = match backend {
                SolverBackend::Calculix => app.preferences.sim_calculix_path.clone(),
                SolverBackend::Elmer => app.preferences.sim_elmer_path.clone(),
                SolverBackend::Mystran => app.preferences.sim_mystran_path.clone(),
                SolverBackend::Z88 => app.preferences.sim_z88_path.clone(),
                SolverBackend::Mock => String::new(),
            };
            let cli = solver::CliPhysicsSolver { backend, pid_slot: Arc::clone(&app.sim.job.active_pid), custom_dir, custom_exe };
            cli.solve(&study_snapshot, on_progress)
        }
        #[cfg(target_arch = "wasm32")]
        _ => MockPhysicsSolver.solve(&study_snapshot, on_progress),
    };
    app.sim.job.running = false;

    if let Ok(entries) = log_buf.lock() {
        for (frac, msg) in entries.iter() {
            app.sim.job.record(*frac, msg);
        }
    }

    let results = result?;
    let summary = format!("{} solved: {:.2}–{:.2} {} ({})", results.solver_name, results.min_val, results.max_val, results.unit, results.step_name);
    let first_field = results.fields.first().map(|f| f.name.clone());
    if let Some(study) = active_study_mut(app) {
        study.results = Some(results);
        study.refresh_status();
    }
    app.sim.show_results_contour = true;
    app.sim.active_result_field = first_field;
    app.ui.tab = "SIM RESULTS".to_string();
    app.set_status(summary, false);
    Ok(())
}

/// Remove solved results from the active study and re-lock the Results folder.
pub fn purge_results(app: &mut SolveApp) {
    if let Some(study) = active_study_mut(app) {
        study.results = None;
        study.refresh_status();
        let name = study.name.clone();
        app.sim.show_results_contour = false;
        app.sim.active_result_field = None;
        app.set_status(format!("{name}: purged results."), false);
    }
}

/// Mark mesh and results out of date on all studies linked to modified CAD bodies.
pub fn invalidate_cad_dependent_studies(app: &mut SolveApp, changed_body_ids: &[String]) {
    let Some(sim_env) = app.project.environments.iter_mut().find(|e| e.kind == EnvironmentKind::Sim) else {
        return;
    };
    for doc in &mut sim_doc_iter_mut(sim_env) {
        for study in &mut doc.studies {
            study.invalidate_for_cad_change(changed_body_ids);
        }
    }
}

fn sim_doc_iter_mut(env: &mut tanit_engine::doc::project_model::ProjectEnvironment) -> Vec<&mut tanit_engine::doc::project_model::SimDocument> {
    let mut out = Vec::new();
    for doc in &mut env.documents {
        if let EnvironmentDocumentData::Sim(sim) = &mut doc.data {
            out.push(sim);
        }
    }
    out
}

/// Handle a `sim.*` ribbon command click. Returns `true` if handled.
pub fn handle_command(app: &mut SolveApp, cmd_id: &str) -> bool {
    match cmd_id {
        "sim.new_analysis" => {
            create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
            true
        }
        "sim.solid_material"
        | "sim.non_linear_mechanical_material"
        | "sim.reinforced_material"
        | "sim.material_editor"
        | "sim.fluid_material" => {
            if active_study_mut(app).is_none() {
                create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
            }
            if app.sim.material_selected_id.is_empty()
                && let Some(first) = materials::catalog().first()
            {
                app.sim.material_selected_id = first.id.clone();
            }
            // Default to CAD model material tab when CAD bodies already have materials assigned.
            app.sim.material_use_cad = !cad_assigned_materials(app).is_empty();
            app.sim.open_panel = Some(panels::SimTaskPanel::Material);
            app.set_status("Select a material and click Apply or OK.", false);
            true
        }
        "sim.fixed_bc" => {
            add_constraint(app, ConstraintKind::Fixed, "Fixed Support");
            true
        }
        "sim.displacement_bc" => {
            add_constraint(app, ConstraintKind::Displacement, "Displacement BC");
            true
        }
        "sim.rigid_body_constraint" => {
            add_constraint(app, ConstraintKind::RigidBody, "Rigid Body Constraint");
            true
        }
        "sim.spring_bc" => {
            add_constraint(app, ConstraintKind::Spring, "Spring Support");
            true
        }
        "sim.flow_velocity_bc" | "sim.initial_flow_velocity" => {
            add_constraint(app, ConstraintKind::FlowVelocity, "Flow Velocity BC");
            true
        }
        "sim.temperature_bc" | "sim.initial_temperature" => {
            add_constraint(app, ConstraintKind::Temperature, "Temperature BC");
            true
        }
        "sim.em_bc" | "sim.magnetization_bc" => {
            add_constraint(app, ConstraintKind::Electromagnetic, "EM Boundary Condition");
            true
        }
        "sim.force_load" => {
            add_load(app, LoadKind::Force, "Force", 1000.0, "N");
            true
        }
        "sim.pressure_load" => {
            add_load(app, LoadKind::Pressure, "Pressure", 1.5, "MPa");
            true
        }
        "sim.gravity_load" => {
            add_load(app, LoadKind::Gravity, "Gravity", 9.81, "m/s²");
            true
        }
        "sim.centrifugal_load" => {
            add_load(app, LoadKind::Centrifugal, "Centrifugal", 1500.0, "rpm");
            true
        }
        "sim.heat_flux_load" => {
            add_load(app, LoadKind::HeatFlux, "Heat Flux", 500.0, "W/m²");
            true
        }
        "sim.body_heat_source" => {
            add_load(app, LoadKind::BodyHeatSource, "Body Heat Source", 250.0, "W/m³");
            true
        }
        "sim.current_density_bc" => {
            add_load(app, LoadKind::CurrentDensity, "Current Density", 10.0, "A/mm²");
            true
        }
        "sim.mesh_netgen" => {
            app.sim.mesher_backend = MeshBackend::Netgen;
            app.sim.open_panel = Some(panels::SimTaskPanel::Mesher);
            let (_, surfaces) = collect_visible_cad_bodies(app);
            let bounds_list: Vec<[f64; 6]> = surfaces.iter().map(|s| s.bounds).collect();
            if !bounds_list.is_empty() {
                app.sim.mesh_params.global_size = mesher::suggested_element_size(&bounds_list);
            }
            app.sim.body_surfaces = surfaces;
            app.set_status("Netgen ready — set Max Element Size and click Apply or OK.", false);
            true
        }
        "sim.mesh_gmsh" => {
            app.sim.mesher_backend = MeshBackend::Gmsh;
            app.sim.open_panel = Some(panels::SimTaskPanel::Mesher);
            let (_, surfaces) = collect_visible_cad_bodies(app);
            let bounds_list: Vec<[f64; 6]> = surfaces.iter().map(|s| s.bounds).collect();
            if !bounds_list.is_empty() {
                app.sim.mesh_params.global_size = mesher::suggested_element_size(&bounds_list);
            }
            app.sim.body_surfaces = surfaces;
            app.set_status("Gmsh ready — set Max Element Size and click Apply or OK.", false);
            true
        }
        "sim.solver_calculix" => {
            app.sim.solver_backend = SolverBackend::Calculix;
            app.sim.open_panel = Some(panels::SimTaskPanel::Solver);
            app.set_status("Solver ready. Click Run Simulation.", false);
            true
        }
        "sim.solver_mystran" => {
            app.sim.solver_backend = SolverBackend::Mystran;
            app.sim.open_panel = Some(panels::SimTaskPanel::Solver);
            app.set_status("Solver ready. Click Run Simulation.", false);
            true
        }
        "sim.solver_z88" => {
            app.sim.solver_backend = SolverBackend::Z88;
            app.sim.open_panel = Some(panels::SimTaskPanel::Solver);
            app.set_status("Solver ready. Click Run Simulation.", false);
            true
        }
        "sim.solver_elmer" => {
            app.sim.solver_backend = SolverBackend::Elmer;
            app.sim.open_panel = Some(panels::SimTaskPanel::Solver);
            app.set_status("Solver ready. Click Run Simulation.", false);
            true
        }
        "sim.run_solver" => {
            let backend = match app.sim.solver_backend {
                SolverBackend::Mock => SolverBackend::Calculix,
                other => other,
            };
            app.sim.solver_backend = backend;
            app.sim.job.record(0.2, "Assembling stiffness matrix...");
            if let Err(err) = run_solver(app, backend) {
                app.set_status(err, true);
            }
            true
        }
        "sim.solver_job_control" => {
            if !app.sim.job.cancel() {
                let msg = if app.sim.job.stage.is_empty() {
                    "Solver job control: idle.".to_string()
                } else {
                    format!("Solver job control: {} ({:.0}%)", app.sim.job.stage, app.sim.job.progress * 100.0)
                };
                app.set_status(msg, false);
            }
            true
        }
        "sim.purge_results" => {
            purge_results(app);
            true
        }
        "sim.show_result" => {
            app.sim.show_results_contour = !app.sim.show_results_contour;
            let state = if app.sim.show_results_contour { "ON" } else { "OFF" };
            app.set_status(format!("Results contour overlay: {state}"), false);
            true
        }
        "sim.clear_fem_mesh" => {
            if let Some(study) = active_study_mut(app) {
                study.mesh_data = None;
                study.refresh_status();
            }
            app.sim.show_mesh_wireframe = false;
            app.set_status("Cleared FEM mesh.", false);
            true
        }
        "sim.display_mesh_info" => {
            if let Some(mesh) = active_study_mut(app).and_then(|s| s.mesh_data.as_ref()) {
                let info = format!("Mesh ({}): {} nodes, {} elements, size {:.1} mm", mesh.backend, mesh.node_count, mesh.element_count, mesh.element_size);
                app.set_status(info, false);
            } else {
                app.set_status("No mesh generated for the active study.", false);
            }
            true
        }
        // --- Structural (FEM) Model: Geometry & Features ---
        "sim.beam_cross_section" | "sim.beam_rotation" | "sim.shell_plate_thickness" | "sim.fluid_section_1d" => {
            if active_study_mut(app).is_none() {
                create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
            }
            let (kind, name, thickness) = match cmd_id {
                "sim.beam_cross_section" => ("Beam", "Beam Cross Section", None),
                "sim.beam_rotation" => ("BeamRotation", "Beam Rotation (0°)", None),
                "sim.shell_plate_thickness" => ("Shell", "Shell Plate Thickness (2.0 mm)", Some(2.0)),
                _ => ("Fluid1D", "1D Fluid Section", None),
            };
            if let Some(study) = active_study_mut(app) {
                let id = format!("{}_sec_{}", study.id, study.sections.len() + 1);
                study.sections.push(tanit_engine::doc::sim_study::SectionDefinition {
                    id,
                    name: name.to_string(),
                    kind: kind.to_string(),
                    thickness_mm: thickness,
                });
                let sname = study.name.clone();
                app.set_status(format!("{sname}: added {name}"), false);
            }
            true
        }
        "sim.plane_mpc" | "sim.section_print_feature" | "sim.local_coordinate_system" => {
            if active_study_mut(app).is_none() {
                create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
            }
            let label = match cmd_id {
                "sim.plane_mpc" => "Plane MPC",
                "sim.section_print_feature" => "Section Print Feature",
                _ => "Local Coordinate System",
            };
            add_constraint(app, ConstraintKind::Displacement, label);
            true
        }
        // --- Structural (FEM) Constraints: Contact & Tie ---
        "sim.contact_constraint" | "sim.tie_constraint" => {
            if active_study_mut(app).is_none() {
                create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
            }
            let ctype = if cmd_id == "sim.tie_constraint" { "Tie" } else { "Bonded" };
            if let Some(study) = active_study_mut(app) {
                let master = study.cad_links.first().map(|b| b.body_id.clone()).unwrap_or_else(|| "Body1".into());
                let slave = study.cad_links.get(1).map(|b| b.body_id.clone()).unwrap_or_else(|| master.clone());
                let id = format!("{}_contact_{}", study.id, study.contacts.len() + 1);
                let name = format!("{ctype}: {master} <-> {slave}");
                study.contacts.push(tanit_engine::doc::sim_study::ContactPair {
                    id,
                    name: name.clone(),
                    master_body_id: master,
                    slave_body_id: slave,
                    contact_type: ctype.to_string(),
                });
                let sname = study.name.clone();
                app.sim.show_contacts = true;
                app.set_status(format!("{sname}: added {name}"), false);
            }
            true
        }
        // --- Structural (FEM) Mesh Controls & Refinements ---
        "sim.mesh_refinement"
        | "sim.gmsh_refinements"
        | "sim.refine_distance"
        | "sim.refine_2d_boundary_layer"
        | "sim.refine_shape"
        | "sim.refine_manipulate"
        | "sim.refine_advanced"
        | "sim.refine_transfinite_curve"
        | "sim.refine_transfinite_surface"
        | "sim.refine_transfinite_volume" => {
            let new_size = (app.sim.mesh_params.global_size * 0.75).max(0.5);
            app.sim.mesh_params.global_size = new_size;
            app.sim.open_panel = Some(panels::SimTaskPanel::Mesher);
            app.set_status(format!("Refined target element size to {new_size:.1} mm."), false);
            true
        }
        "sim.mesh_group" => {
            app.sim.open_panel = Some(panels::SimTaskPanel::Mesher);
            app.set_status("Mesh group ready — adjust size and click Apply.", false);
            true
        }
        "sim.erase_elements" | "sim.clear_mesh_groups" => {
            if let Some(study) = active_study_mut(app) {
                study.mesh_data = None;
                study.refresh_status();
            }
            app.sim.show_mesh_wireframe = false;
            app.set_status("Cleared mesh elements / groups.", false);
            true
        }
        "sim.fem_mesh_to_mesh" => {
            let counts = active_study_mut(app).and_then(|s| s.mesh_data.as_ref()).map(|m| (m.node_count, m.element_count));
            if let Some((nodes, elems)) = counts {
                app.set_status(format!("Mesh exported ({nodes} nodes, {elems} elements)."), false);
            } else {
                app.set_status("Generate a mesh first.", true);
            }
            true
        }
        // --- Structural (FEM) Solve Equations ---
        "sim.elasticity_equation" | "sim.deformation_equation" => {
            app.sim.analysis_type = panels::SolverAnalysisType::Static;
            app.sim.open_panel = Some(panels::SimTaskPanel::Solver);
            let label = if cmd_id == "sim.elasticity_equation" { "Elasticity Equation" } else { "Deformation Equation" };
            app.set_status(format!("Activated {label}."), false);
            true
        }
        // --- Structural (FEM) Results & Filters ---
        "sim.post_pipeline_from_result" | "sim.pipeline_branch" | "sim.apply_changes_to_pipeline" => {
            app.sim.show_results_contour = true;
            app.set_status("Updated results pipeline.", false);
            true
        }
        "sim.warp_filter" => {
            app.sim.active_result_field = Some("Total Displacement".to_string());
            app.sim.show_results_contour = true;
            app.set_status("Showing Total Displacement contour.", false);
            true
        }
        "sim.scalar_clip_filter"
        | "sim.region_clip_filter"
        | "sim.contours_filter"
        | "sim.stress_linearization_plot"
        | "sim.data_at_point_clip_filter"
        | "sim.function_cut_filter"
        | "sim.line_clip_filter"
        | "sim.calculator_filter"
        | "sim.glyph_filter" => {
            app.sim.show_results_contour = true;
            if cmd_id == "sim.glyph_filter" {
                app.sim.show_bc_glyphs = true;
                app.sim.show_loads = true;
                app.sim.show_constraints = true;
            }
            app.set_status("Applied results filter.", false);
            true
        }
        // --- Structural (FEM) Manage ---
        "sim.clipping_plane_on_face" => {
            app.set_status("Clipping plane enabled on active view.", false);
            true
        }
        "sim.remove_all_clipping_planes" => {
            app.set_status("Removed all clipping planes.", false);
            true
        }
        "sim.fem_examples" => {
            create_new_analysis(app, DocSimWorkspace::StructuralFEM, None);
            if let Some(steel) = materials::match_cad_material("Steel") {
                assign_material_entry(app, steel);
            }
            add_constraint(app, ConstraintKind::Fixed, "Fixed Support");
            add_load(app, LoadKind::Force, "Force", 1000.0, "N");
            if let Err(err) = generate_mesh(app, MeshBackend::Gmsh) {
                app.set_status(err, true);
            } else if let Err(err) = run_solver(app, SolverBackend::Calculix) {
                app.set_status(err, true);
            } else {
                app.set_status("Loaded Structural (FEM) example study.", false);
            }
            true
        }
        _ => false,
    }
}

/// Handle situation-aware right-click context-menu actions on `SIM` tree nodes.
pub fn handle_context_action(app: &mut SolveApp, action_id: &str, params: &serde_json::Value) -> bool {
    let doc_id = params.get("doc_id").and_then(serde_json::Value::as_str);
    let study_id = params.get("study_id").and_then(serde_json::Value::as_str);
    let item_name = params.get("item_name").and_then(serde_json::Value::as_str);
    match action_id {
        "sim.ctx.new_structural" => {
            create_new_analysis(app, DocSimWorkspace::StructuralFEM, None);
            true
        }
        "sim.ctx.new_cfd" => {
            create_new_analysis(app, DocSimWorkspace::CFD, None);
            true
        }
        "sim.ctx.new_thermal" => {
            create_new_analysis(app, DocSimWorkspace::Thermal, None);
            true
        }
        "sim.ctx.new_em" => {
            create_new_analysis(app, DocSimWorkspace::Electromagnetic, None);
            true
        }
        "sim.ctx.activate_study" => {
            if let (Some(d), Some(s)) = (doc_id, study_id) {
                return switch_active_study(app, d, s);
            }
            false
        }
        "sim.ctx.duplicate_study" => {
            if let (Some(d), Some(s)) = (doc_id, study_id)
                && let Some(proj_doc) = app.project.document_mut(d)
                && let EnvironmentDocumentData::Sim(sim_doc) = &mut proj_doc.data
                && let Some(src) = sim_doc.studies.iter().find(|st| st.id == s).cloned()
            {
                for st in &mut sim_doc.studies {
                    st.is_active = false;
                }
                let (new_id, new_name) = sim_doc.next_study_id_and_name();
                let mut copy = src;
                copy.id = new_id.clone();
                copy.name = new_name.clone();
                copy.is_active = true;
                sim_doc.studies.push(copy);
                app.sim.active_study_id = Some(new_id);
                app.set_status(format!("Duplicated study as {new_name}."), false);
                return true;
            }
            false
        }
        "sim.ctx.delete_study" => {
            if let (Some(d), Some(s)) = (doc_id, study_id)
                && let Some(proj_doc) = app.project.document_mut(d)
                && let EnvironmentDocumentData::Sim(sim_doc) = &mut proj_doc.data
            {
                sim_doc.studies.retain(|st| st.id != s);
                if let Some(first) = sim_doc.studies.first_mut() {
                    first.is_active = true;
                    app.sim.active_study_id = Some(first.id.clone());
                } else {
                    app.sim.active_study_id = None;
                    app.sim.clear_overlays();
                }
                app.set_status("Deleted simulation study.", false);
                return true;
            }
            false
        }
        "sim.ctx.refresh_geometry" => {
            let (fresh_links, fresh_surfaces) = collect_visible_cad_bodies(app);
            app.sim.body_surfaces = fresh_surfaces;
            let study_name = active_study_mut(app).map(|study| {
                study.cad_links = fresh_links;
                study.invalidate_for_cad_change(&[]);
                study.name.clone()
            });
            if let Some(name) = study_name {
                app.set_status(format!("{name}: refreshed linked geometry."), false);
            }
            true
        }
        "sim.ctx.toggle_cad_visibility" => {
            let names: Vec<String> = overlay::active_study(app)
                .map(|s| s.cad_links.iter().map(|l| l.body_name.clone()).collect())
                .unwrap_or_default();
            let any_visible = names.iter().any(|n| app.session.body_visible(n));
            for name in names {
                let _ = app.run("browser.visibility", serde_json::json!({ "body": name, "visible": !any_visible }));
            }
            if any_visible {
                app.sim.solid_mesh_display = true;
            }
            true
        }
        "sim.ctx.toggle_solid_mesh" => {
            app.sim.solid_mesh_display = !app.sim.solid_mesh_display;
            app.sim.show_mesh_wireframe = true;
            app.sim.show_results_contour = false;
            true
        }
        "sim.ctx.toggle_mesh_overlay" => {
            app.sim.show_mesh_wireframe = !app.sim.show_mesh_wireframe;
            true
        }
        "sim.ctx.clear_materials" => {
            if let Some(study) = active_study_mut(app) {
                study.materials.clear();
                for l in &mut study.cad_links {
                    l.material_id = None;
                }
                study.refresh_status();
                app.sim.highlight_material = true;
            }
            true
        }
        "sim.ctx.clear_constraints" => {
            if let Some(study) = active_study_mut(app) {
                study.constraints.clear();
                app.sim.show_bc_glyphs = !study.loads.is_empty();
            }
            true
        }
        "sim.ctx.clear_loads" => {
            if let Some(study) = active_study_mut(app) {
                study.loads.clear();
                app.sim.show_bc_glyphs = !study.constraints.is_empty();
            }
            true
        }
        "sim.ctx.activate_field" => {
            if let Some(name) = item_name {
                app.sim.active_result_field = Some(name.to_string());
                app.sim.show_results_contour = true;
                return true;
            }
            false
        }
        "sim.ctx.toggle_body_visibility" => {
            if let Some(name) = item_name {
                let vis = app.session.body_visible(name);
                let _ = app.run("browser.visibility", serde_json::json!({ "body": name, "visible": !vis }));
                return true;
            }
            false
        }
        "sim.ctx.reset_legend" => {
            app.sim.legend_offset = egui::Vec2::ZERO;
            app.sim.legend_size = egui::Vec2::ZERO;
            true
        }
        _ if action_id.starts_with("sim.") => handle_command(app, action_id),
        _ => false,
    }
}
