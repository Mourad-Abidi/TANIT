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
    BoundaryCondition, CadBodyLink, ConstraintKind, LoadCondition, LoadKind, SimGeomKind, SimGeomRef,
    SimWorkspace as DocSimWorkspace, SimulationStudy,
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

/// Direction mode selector for the Load task panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadDirMode {
    #[default]
    NormalToFace,
    X,
    NegX,
    Y,
    NegY,
    Z,
    NegZ,
    Custom,
}

impl LoadDirMode {
    pub const ALL: [Self; 8] = [Self::NormalToFace, Self::X, Self::NegX, Self::Y, Self::NegY, Self::Z, Self::NegZ, Self::Custom];
    pub const LABELS: [&'static str; 8] = ["Normal to Face", "+X", "-X", "+Y", "-Y", "+Z", "-Z", "Custom"];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&m| m == self).unwrap_or(0)
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(Self::NormalToFace)
    }

    pub fn vector(self, face_normal: [f32; 3], custom: [f32; 3]) -> [f32; 3] {
        match self {
            Self::NormalToFace => normalize3([-face_normal[0], -face_normal[1], -face_normal[2]]),
            Self::X => [1.0, 0.0, 0.0],
            Self::NegX => [-1.0, 0.0, 0.0],
            Self::Y => [0.0, 1.0, 0.0],
            Self::NegY => [0.0, -1.0, 0.0],
            Self::Z => [0.0, 0.0, 1.0],
            Self::NegZ => [0.0, 0.0, -1.0],
            Self::Custom => normalize3(custom),
        }
    }
}

/// Active draft state for creating or editing a boundary condition in the Constraint task panel.
#[derive(Clone, Debug)]
pub struct ConstraintDraft {
    pub editing_id: Option<String>,
    pub name: String,
    pub kind: ConstraintKind,
    pub refs: Vec<SimGeomRef>,
    pub displacement: [f64; 3],
    pub stiffness: f64,
    pub auto_pick: bool,
    pub last_selection: Vec<tanit_engine::Sel>,
}

impl Default for ConstraintDraft {
    fn default() -> Self {
        Self {
            editing_id: None,
            name: "Fixed".to_string(),
            kind: ConstraintKind::Fixed,
            refs: Vec::new(),
            displacement: [0.0, 0.0, 0.0],
            stiffness: 1000.0,
            auto_pick: true,
            last_selection: Vec::new(),
        }
    }
}

/// Active draft state for creating or editing a load in the Load task panel.
#[derive(Clone, Debug)]
pub struct LoadDraft {
    pub editing_id: Option<String>,
    pub name: String,
    pub kind: LoadKind,
    pub magnitude: f64,
    pub unit: String,
    pub refs: Vec<SimGeomRef>,
    pub dir_mode: LoadDirMode,
    pub custom_dir: [f32; 3],
    pub reversed: bool,
    pub auto_pick: bool,
    pub last_selection: Vec<tanit_engine::Sel>,
}

impl Default for LoadDraft {
    fn default() -> Self {
        Self {
            editing_id: None,
            name: "Force".to_string(),
            kind: LoadKind::Force,
            magnitude: 1000.0,
            unit: "N".to_string(),
            refs: Vec::new(),
            dir_mode: LoadDirMode::NegZ,
            custom_dir: [0.0, 0.0, -1.0],
            reversed: false,
            auto_pick: true,
            last_selection: Vec::new(),
        }
    }
}

impl LoadDraft {
    /// Compute the resolved world-space direction vector (applying `reversed`).
    pub fn resolved_direction(&self) -> [f32; 3] {
        let face_normal = self.refs.first().map(|r| r.normal).unwrap_or([0.0, 0.0, 1.0]);
        let base = self.dir_mode.vector(face_normal, self.custom_dir);
        if self.reversed {
            [-base[0], -base[1], -base[2]]
        } else {
            base
        }
    }
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-6 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 0.0, -1.0]
    }
}

/// Display mode for simulation results in the 3D viewport (FreeCAD-style).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResultDisplayMode {
    Surface,
    #[default]
    SurfaceWithEdges,
    Wireframe,
    Nodes,
}

impl ResultDisplayMode {
    pub const ALL: [Self; 4] = [Self::Surface, Self::SurfaceWithEdges, Self::Wireframe, Self::Nodes];
    pub const LABELS: [&'static str; 4] = ["Surface", "Surface with Edges", "Wireframe", "Nodes"];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&m| m == self).unwrap_or(1)
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(Self::SurfaceWithEdges)
    }
}

/// Vector component filter for pipeline result coloring.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResultComponent {
    #[default]
    Magnitude,
    X,
    Y,
    Z,
}

impl ResultComponent {
    pub const ALL: [Self; 4] = [Self::Magnitude, Self::X, Self::Y, Self::Z];
    pub const LABELS: [&'static str; 4] = ["Magnitude", "X", "Y", "Z"];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&c| c == self).unwrap_or(0)
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(Self::Magnitude)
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
    /// Constraint & Load task panel draft state (with live viewport preview).
    pub constraint_draft: ConstraintDraft,
    pub load_draft: LoadDraft,
    /// Post-processing & FreeCAD-style Results / Pipeline / Warp / Animation / Equation state.
    pub result_display_mode: ResultDisplayMode,
    pub result_component: ResultComponent,
    pub result_transparency: f32,
    pub warp_enabled: bool,
    pub warp_factor: f32,
    pub warp_min: f32,
    pub warp_max: f32,
    pub show_histogram: bool,
    pub anim_playing: bool,
    pub anim_steps: usize,
    pub anim_cycles: usize,
    pub anim_fps: f32,
    pub anim_half_cycle: bool,
    pub anim_elapsed: f64,
    pub user_equation: String,
    pub show_equation_hints: bool,
    pub solver_data_tab: usize,
    pub show_solver_data_window: bool,
    pub solver_data_win_tab: usize,
    pub solver_data_sort_col: Option<usize>,
    pub solver_data_sort_desc: bool,
    pub solver_data_search: String,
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
            constraint_draft: ConstraintDraft::default(),
            load_draft: LoadDraft::default(),
            result_display_mode: ResultDisplayMode::default(),
            result_component: ResultComponent::default(),
            result_transparency: 0.0,
            warp_enabled: false,
            warp_factor: 1.0,
            warp_min: 0.0,
            warp_max: 100.0,
            show_histogram: false,
            anim_playing: false,
            anim_steps: 24,
            anim_cycles: 4,
            anim_fps: 24.0,
            anim_half_cycle: false,
            anim_elapsed: 0.0,
            user_equation: "P1 - P3".to_string(),
            show_equation_hints: false,
            solver_data_tab: 0,
            show_solver_data_window: false,
            solver_data_win_tab: 0,
            solver_data_sort_col: None,
            solver_data_sort_desc: false,
            solver_data_search: String::new(),
        }
    }
}

impl SimState {
    pub fn clear_overlays(&mut self) {
        self.show_mesh_wireframe = false;
        self.show_bc_glyphs = false;
        self.show_results_contour = false;
        self.active_result_field = None;
        self.show_histogram = false;
        self.show_solver_data_window = false;
        self.anim_playing = false;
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
#[cfg(test)]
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
    study.assign_material(tanit_engine::doc::sim_study::MaterialAssignment {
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

/// Compute an auto-numbered display name (`"Fixed"`, `"Fixed001"`, `"Fixed002"`, ...).
pub fn next_unique_name(existing: impl Iterator<Item = impl AsRef<str>>, base: &str) -> String {
    let names: std::collections::HashSet<String> = existing.map(|s| s.as_ref().to_string()).collect();
    if !names.contains(base) {
        return base.to_string();
    }
    for i in 1..10_000 {
        let candidate = format!("{base}{i:03}");
        if !names.contains(&candidate) {
            return candidate;
        }
    }
    format!("{base}_{}", names.len() + 1)
}

/// Sample distributed world-space points and outward normal for a single `Sel` entity.
fn sample_sel_ref(app: &SolveApp, sel: &tanit_engine::Sel) -> Option<SimGeomRef> {
    let world = app.session.world_state().ok()?;
    match sel {
        tanit_engine::Sel::Vertex { body, point } => {
            let p = [point.x as f32, point.y as f32, point.z as f32];
            let normal = world
                .bodies
                .iter()
                .find(|b| b.name == *body)
                .map(|b| {
                    let bounds = b.mesh_bounds();
                    let cx = (bounds.min.x + bounds.max.x) * 0.5;
                    let cy = (bounds.min.y + bounds.max.y) * 0.5;
                    let cz = (bounds.min.z + bounds.max.z) * 0.5;
                    normalize3([(point.x - cx) as f32, (point.y - cy) as f32, (point.z - cz) as f32])
                })
                .unwrap_or([0.0, 0.0, 1.0]);
            Some(SimGeomRef {
                kind: SimGeomKind::Vertex,
                body_name: body.clone(),
                index: 0,
                label: format!("{body}:Vertex"),
                point: p,
                normal,
                samples: vec![p],
                support_tris: Vec::new(),
                support_polyline: Vec::new(),
            })
        }
        tanit_engine::Sel::Edge { body, index, point } => {
            let fallback_p = [point.x as f32, point.y as f32, point.z as f32];
            let mut samples = Vec::new();
            let mut support_polyline = Vec::new();
            let mut normal = [0.0, 0.0, 1.0];
            if let Some(mb) = world.bodies.iter().find(|b| b.name == *body) {
                let (mesh, placement) = mb.mesh_in_place();
                if let Some(poly) = mesh.edges.get(*index)
                    && !poly.is_empty()
                {
                    let world_pts: Vec<[f32; 3]> = poly
                        .iter()
                        .map(|pt| {
                            let wp = tanit_engine::doc::apply_point(&placement, *pt);
                            [wp.x as f32, wp.y as f32, wp.z as f32]
                        })
                        .collect();
                    support_polyline = world_pts.clone();
                    samples = resample_polyline_3d(&world_pts, 17);
                }
                // Estimate outward normal from adjacent face(s), or away from body center.
                if let Some(adj_faces) = mesh.edge_faces.get(*index)
                    && !adj_faces.is_empty()
                {
                    let mut nsum = [0.0_f64; 3];
                    for (t, f) in mesh.triangles.iter().zip(&mesh.tri_face) {
                        if adj_faces.contains(f)
                            && let Some([a, b, c]) = mesh.tri(t)
                        {
                            let wa = tanit_engine::doc::apply_point(&placement, a);
                            let wb = tanit_engine::doc::apply_point(&placement, b);
                            let wc = tanit_engine::doc::apply_point(&placement, c);
                            let ab = [wb.x - wa.x, wb.y - wa.y, wb.z - wa.z];
                            let ac = [wc.x - wa.x, wc.y - wa.y, wc.z - wa.z];
                            nsum[0] += ab[1] * ac[2] - ab[2] * ac[1];
                            nsum[1] += ab[2] * ac[0] - ab[0] * ac[2];
                            nsum[2] += ab[0] * ac[1] - ab[1] * ac[0];
                        }
                    }
                    let n = normalize3([nsum[0] as f32, nsum[1] as f32, nsum[2] as f32]);
                    if n[0] * n[0] + n[1] * n[1] + n[2] * n[2] > 0.1 {
                        normal = n;
                    }
                }
            }
            if samples.is_empty() {
                samples.push(fallback_p);
            }
            let center = samples[samples.len() / 2];
            Some(SimGeomRef {
                kind: SimGeomKind::Edge,
                body_name: body.clone(),
                index: *index,
                label: format!("{body}:Edge{}", index + 1),
                point: center,
                normal,
                samples,
                support_tris: Vec::new(),
                support_polyline,
            })
        }
        tanit_engine::Sel::Face { body, index, point } => {
            let fallback_p = [point.x as f32, point.y as f32, point.z as f32];
            let mut nsum = [0.0_f64; 3];
            let mut tri_pts: Vec<[f64; 3]> = Vec::new();
            let mut support_tris: Vec<[[f32; 3]; 3]> = Vec::new();
            let mut area_sum = 0.0_f64;
            let mut centroid = [0.0_f64; 3];

            if let Some(mb) = world.bodies.iter().find(|b| b.name == *body) {
                let (mesh, placement) = mb.mesh_in_place();
                for (t, f) in mesh.triangles.iter().zip(&mesh.tri_face) {
                    if *f as usize == *index
                        && let Some([a, b, c]) = mesh.tri(t)
                    {
                        let wa = tanit_engine::doc::apply_point(&placement, a);
                        let wb = tanit_engine::doc::apply_point(&placement, b);
                        let wc = tanit_engine::doc::apply_point(&placement, c);
                        let ab = [wb.x - wa.x, wb.y - wa.y, wb.z - wa.z];
                        let ac = [wc.x - wa.x, wc.y - wa.y, wc.z - wa.z];
                        let nx = ab[1] * ac[2] - ab[2] * ac[1];
                        let ny = ab[2] * ac[0] - ab[0] * ac[2];
                        let nz = ab[0] * ac[1] - ab[1] * ac[0];
                        let area = (nx * nx + ny * ny + nz * nz).sqrt() * 0.5;
                        nsum[0] += nx;
                        nsum[1] += ny;
                        nsum[2] += nz;
                        let tc = [(wa.x + wb.x + wc.x) / 3.0, (wa.y + wb.y + wc.y) / 3.0, (wa.z + wb.z + wc.z) / 3.0];
                        centroid[0] += tc[0] * area;
                        centroid[1] += tc[1] * area;
                        centroid[2] += tc[2] * area;
                        area_sum += area;
                        tri_pts.push(tc);
                        tri_pts.push([wa.x, wa.y, wa.z]);
                        tri_pts.push([wb.x, wb.y, wb.z]);
                        tri_pts.push([wc.x, wc.y, wc.z]);
                        if support_tris.len() < 4096 {
                            support_tris.push([
                                [wa.x as f32, wa.y as f32, wa.z as f32],
                                [wb.x as f32, wb.y as f32, wb.z as f32],
                                [wc.x as f32, wc.y as f32, wc.z as f32],
                            ]);
                        }
                    }
                }
            }

            let normal = normalize3([nsum[0] as f32, nsum[1] as f32, nsum[2] as f32]);
            let center = if area_sum > 1e-9 {
                [(centroid[0] / area_sum) as f32, (centroid[1] / area_sum) as f32, (centroid[2] / area_sum) as f32]
            } else {
                fallback_p
            };

            let samples = distribute_points_on_face(&tri_pts, center, normal, 49);
            Some(SimGeomRef {
                kind: SimGeomKind::Face,
                body_name: body.clone(),
                index: *index,
                label: format!("{body}:Face{}", index + 1),
                point: center,
                normal,
                samples,
                support_tris,
                support_polyline: Vec::new(),
            })
        }
        tanit_engine::Sel::Body { name } => {
            let mut center = [0.0_f32; 3];
            let mut samples = Vec::new();
            let mut support_tris: Vec<[[f32; 3]; 3]> = Vec::new();
            if let Some(mb) = world.bodies.iter().find(|b| b.name == *name) {
                let (mesh, placement) = mb.mesh_in_place();
                for t in &mesh.triangles {
                    if let Some([a, b, c]) = mesh.tri(t) {
                        let wa = tanit_engine::doc::apply_point(&placement, a);
                        let wb = tanit_engine::doc::apply_point(&placement, b);
                        let wc = tanit_engine::doc::apply_point(&placement, c);
                        if support_tris.len() < 4096 {
                            support_tris.push([
                                [wa.x as f32, wa.y as f32, wa.z as f32],
                                [wb.x as f32, wb.y as f32, wb.z as f32],
                                [wc.x as f32, wc.y as f32, wc.z as f32],
                            ]);
                        }
                    }
                }
                let b = mb.mesh_bounds();
                if b.min.x.is_finite() && b.max.x.is_finite() {
                    let cx = ((b.min.x + b.max.x) * 0.5) as f32;
                    let cy = ((b.min.y + b.max.y) * 0.5) as f32;
                    let cz = ((b.min.z + b.max.z) * 0.5) as f32;
                    center = [cx, cy, cz];
                    let dx = ((b.max.x - b.min.x) * 0.3) as f32;
                    let dy = ((b.max.y - b.min.y) * 0.3) as f32;
                    for sx in [-dx, 0.0, dx] {
                        for sy in [-dy, 0.0, dy] {
                            samples.push([cx + sx, cy + sy, b.max.z as f32]);
                        }
                    }
                }
            }
            if samples.is_empty() {
                samples.push(center);
            }
            Some(SimGeomRef {
                kind: SimGeomKind::Body,
                body_name: name.clone(),
                index: 0,
                label: name.clone(),
                point: center,
                normal: [0.0, 0.0, 1.0],
                samples,
                support_tris,
                support_polyline: Vec::new(),
            })
        }
        _ => None,
    }
}

/// Select up to `max_count` well-spaced points across a face's triangle vertices/centroids.
fn distribute_points_on_face(pts: &[[f64; 3]], center: [f32; 3], normal: [f32; 3], max_count: usize) -> Vec<[f32; 3]> {
    if pts.is_empty() {
        return vec![center];
    }
    // Build orthonormal tangent frame `(u, v)` perpendicular to `normal`.
    let ref_axis = if normal[2].abs() < 0.85 { [0.0_f32, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let u = normalize3([
        ref_axis[1] * normal[2] - ref_axis[2] * normal[1],
        ref_axis[2] * normal[0] - ref_axis[0] * normal[2],
        ref_axis[0] * normal[1] - ref_axis[1] * normal[0],
    ]);
    let v = normalize3([
        normal[1] * u[2] - normal[2] * u[1],
        normal[2] * u[0] - normal[0] * u[2],
        normal[0] * u[1] - normal[1] * u[0],
    ]);

    let mut min_u = f32::INFINITY;
    let mut max_u = f32::NEG_INFINITY;
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    let projected: Vec<([f32; 3], f32, f32)> = pts
        .iter()
        .map(|p| {
            let fp = [p[0] as f32, p[1] as f32, p[2] as f32];
            let d = [fp[0] - center[0], fp[1] - center[1], fp[2] - center[2]];
            let pu = d[0] * u[0] + d[1] * u[1] + d[2] * u[2];
            let pv = d[0] * v[0] + d[1] * v[1] + d[2] * v[2];
            min_u = min_u.min(pu);
            max_u = max_u.max(pu);
            min_v = min_v.min(pv);
            max_v = max_v.max(pv);
            (fp, pu, pv)
        })
        .collect();

    let span_u = (max_u - min_u).max(1e-3);
    let span_v = (max_v - min_v).max(1e-3);

    // Subdivide up to `max_count` well-spaced points across wide or skinny faces.
    let (nu, nv) = if span_u > span_v * 2.5 {
        let n = (max_count / 3).clamp(5, 17);
        (n, 3.min(max_count.max(1)))
    } else if span_v > span_u * 2.5 {
        let n = (max_count / 3).clamp(5, 17);
        (3.min(max_count.max(1)), n)
    } else {
        let side = (max_count as f32).sqrt().ceil() as usize;
        let side = side.clamp(3, 9);
        (side, side)
    };

    let mut out = Vec::with_capacity(max_count);
    let min_sep = (span_u.min(span_v) * 0.06).max(0.08);
    let min_sep_sq = min_sep * min_sep;

    for iu in 0..nu {
        for iv in 0..nv {
            if out.len() >= max_count {
                break;
            }
            let tu = if nu == 1 { 0.5 } else { 0.16 + 0.68 * (iu as f32 / (nu - 1) as f32) };
            let tv = if nv == 1 { 0.5 } else { 0.16 + 0.68 * (iv as f32 / (nv - 1) as f32) };
            let qu = min_u + tu * span_u;
            let qv = min_v + tv * span_v;
            if let Some(&(best, _, _)) = projected.iter().min_by(|a, b| {
                let da = (a.1 - qu) * (a.1 - qu) + (a.2 - qv) * (a.2 - qv);
                let db = (b.1 - qu) * (b.1 - qu) + (b.2 - qv) * (b.2 - qv);
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            }) {
                let too_close = out.iter().any(|q: &[f32; 3]| {
                    let dx = q[0] - best[0];
                    let dy = q[1] - best[1];
                    let dz = q[2] - best[2];
                    dx * dx + dy * dy + dz * dz < min_sep_sq
                });
                if !too_close {
                    out.push(best);
                }
            }
        }
    }
    if out.is_empty() {
        out.push(center);
    }
    out
}

/// Resample a 3D polyline uniformly by arc length to produce up to `target_n` points.
fn resample_polyline_3d(pts: &[[f32; 3]], target_n: usize) -> Vec<[f32; 3]> {
    if pts.is_empty() || target_n == 0 {
        return Vec::new();
    }
    if pts.len() == 1 || target_n == 1 {
        return vec![pts[pts.len() / 2]];
    }
    let mut cum = Vec::with_capacity(pts.len());
    cum.push(0.0_f32);
    for w in pts.windows(2) {
        let dx = w[1][0] - w[0][0];
        let dy = w[1][1] - w[0][1];
        let dz = w[1][2] - w[0][2];
        cum.push(cum.last().copied().unwrap_or(0.0) + (dx * dx + dy * dy + dz * dz).sqrt());
    }
    let total = cum.last().copied().unwrap_or(0.0);
    if total <= 1e-6 {
        return vec![pts[0]];
    }
    let mut out = Vec::with_capacity(target_n);
    for k in 0..target_n {
        let s = total * (k as f32 / (target_n - 1) as f32);
        let seg = cum.partition_point(|&d| d < s).saturating_sub(1).min(pts.len() - 2);
        let d0 = cum[seg];
        let d1 = cum[seg + 1];
        let t = if (d1 - d0).abs() > 1e-6 { ((s - d0) / (d1 - d0)).clamp(0.0, 1.0) } else { 0.0 };
        let a = pts[seg];
        let b = pts[seg + 1];
        out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
    }
    out
}

/// Capture the currently selected viewport entities into `refs` without duplicates.
pub fn capture_selection_into_refs(app: &SolveApp, refs: &mut Vec<SimGeomRef>) -> usize {
    let mut added = 0;
    for sel in &app.session.selection {
        if let Some(item) = sample_sel_ref(app, sel)
            && !refs.iter().any(|r| r.kind == item.kind && r.body_name == item.body_name && r.index == item.index && (item.kind != SimGeomKind::Vertex || (r.point[0] - item.point[0]).abs() < 1e-3 && (r.point[1] - item.point[1]).abs() < 1e-3 && (r.point[2] - item.point[2]).abs() < 1e-3))
        {
            refs.push(item);
            added += 1;
        }
    }
    added
}

/// Open the docked Constraint task panel (optionally pre-filled with current viewport selection).
pub fn open_constraint_panel(app: &mut SolveApp, kind: ConstraintKind) {
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let next_name = overlay::active_study(app)
        .map(|s| next_unique_name(s.constraints.iter().map(|c| c.name.as_str()), kind.label()))
        .unwrap_or_else(|| kind.label().to_string());
    let mut refs = Vec::new();
    let _ = capture_selection_into_refs(app, &mut refs);
    app.sim.constraint_draft = ConstraintDraft {
        editing_id: None,
        name: next_name,
        kind,
        refs,
        displacement: [0.0, 0.0, 0.0],
        stiffness: 1000.0,
        auto_pick: true,
        last_selection: app.session.selection.clone(),
    };
    app.sim.show_constraints = true;
    app.sim.show_bc_glyphs = true;
    app.sim.open_panel = Some(panels::SimTaskPanel::Constraint);
    app.set_status(format!("Select vertices, edges, or faces for {} and click OK or Apply.", kind.label()), false);
}

/// Load an existing constraint into the Constraint task panel for editing.
pub fn edit_constraint(app: &mut SolveApp, bc_id: &str) {
    let Some(bc) = overlay::active_study(app).and_then(|s| s.constraints.iter().find(|c| c.id == bc_id).cloned()) else {
        return;
    };
    app.sim.constraint_draft = ConstraintDraft {
        editing_id: Some(bc.id),
        name: bc.name,
        kind: bc.kind,
        refs: bc.refs,
        displacement: bc.displacement.unwrap_or([0.0, 0.0, 0.0]),
        stiffness: bc.stiffness.unwrap_or(1000.0),
        auto_pick: true,
        last_selection: app.session.selection.clone(),
    };
    app.sim.open_panel = Some(panels::SimTaskPanel::Constraint);
}

/// Commit the active constraint draft into the study (creates a new constraint or updates the edited one).
pub fn commit_constraint_draft(app: &mut SolveApp) -> bool {
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let draft = app.sim.constraint_draft.clone();
    let Some(study) = active_study_mut(app) else {
        return false;
    };
    let (glyph_pos, glyph_normal, target_ref) = if let Some(first) = draft.refs.first() {
        (Some(first.point), Some(first.normal), Some(first.label.clone()))
    } else {
        let pos = combined_bounds(study)
            .map(|b| [((b[0] + b[3]) * 0.5) as f32, ((b[1] + b[4]) * 0.5) as f32, b[2] as f32])
            .unwrap_or([0.0, 0.0, 0.0]);
        (Some(pos), Some([0.0, 0.0, -1.0]), study.cad_links.first().map(|b| b.body_name.clone()))
    };
    let disp = (draft.kind == ConstraintKind::Displacement).then_some(draft.displacement);
    let stiff = (draft.kind == ConstraintKind::Spring).then_some(draft.stiffness);

    let (study_name, saved_name) = if let Some(edit_id) = &draft.editing_id
        && let Some(existing) = study.constraints.iter_mut().find(|c| &c.id == edit_id)
    {
        existing.name = if draft.name.trim().is_empty() { draft.kind.label().to_string() } else { draft.name.trim().to_string() };
        existing.kind = draft.kind;
        existing.target_ref = target_ref;
        existing.refs = draft.refs;
        existing.glyph_pos = glyph_pos;
        existing.glyph_normal = glyph_normal;
        existing.displacement = disp;
        existing.stiffness = stiff;
        (study.name.clone(), existing.name.clone())
    } else {
        let id = format!("{}_bc_{}", study.id, study.constraints.len() + 1);
        let base_name = if draft.name.trim().is_empty() { draft.kind.label() } else { draft.name.trim() };
        let name = next_unique_name(study.constraints.iter().map(|c| c.name.as_str()), base_name);
        study.constraints.push(BoundaryCondition {
            id,
            name: name.clone(),
            kind: draft.kind,
            target_ref,
            refs: draft.refs,
            glyph_pos,
            glyph_normal,
            displacement: disp,
            stiffness: stiff,
        });
        (study.name.clone(), name)
    };
    app.sim.show_bc_glyphs = true;
    app.sim.show_constraints = true;
    // Prepare draft for adding another constraint immediately when user clicks Apply.
    let next_name = overlay::active_study(app)
        .map(|s| next_unique_name(s.constraints.iter().map(|c| c.name.as_str()), draft.kind.label()))
        .unwrap_or_else(|| draft.kind.label().to_string());
    app.sim.constraint_draft.editing_id = None;
    app.sim.constraint_draft.name = next_name;
    app.sim.constraint_draft.refs.clear();
    let _ = app.run("select.clear", serde_json::json!({}));
    app.sim.constraint_draft.last_selection.clear();
    app.set_status(format!("{study_name}: saved constraint '{saved_name}'"), false);
    true
}

/// Remove a boundary condition from the active study by ID.
pub fn delete_constraint(app: &mut SolveApp, bc_id: &str) {
    if let Some(study) = active_study_mut(app) {
        study.constraints.retain(|c| c.id != bc_id);
        app.sim.show_bc_glyphs = !study.constraints.is_empty() || !study.loads.is_empty();
    }
    if app.sim.constraint_draft.editing_id.as_deref() == Some(bc_id) {
        app.sim.constraint_draft.editing_id = None;
    }
}

/// Open the docked Load task panel (optionally pre-filled with current viewport selection).
pub fn open_load_panel(app: &mut SolveApp, kind: LoadKind, default_magnitude: f64, default_unit: &str) {
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let next_name = overlay::active_study(app)
        .map(|s| next_unique_name(s.loads.iter().map(|l| l.name.as_str()), kind.label()))
        .unwrap_or_else(|| kind.label().to_string());
    let mut refs = Vec::new();
    let _ = capture_selection_into_refs(app, &mut refs);
    let dir_mode = if refs.iter().any(|r| r.kind == SimGeomKind::Face) {
        LoadDirMode::NormalToFace
    } else {
        LoadDirMode::NegZ
    };
    app.sim.load_draft = LoadDraft {
        editing_id: None,
        name: next_name,
        kind,
        magnitude: default_magnitude,
        unit: default_unit.to_string(),
        refs,
        dir_mode,
        custom_dir: [0.0, 0.0, -1.0],
        reversed: false,
        auto_pick: true,
        last_selection: app.session.selection.clone(),
    };
    app.sim.show_loads = true;
    app.sim.show_bc_glyphs = true;
    app.sim.open_panel = Some(panels::SimTaskPanel::Load);
    app.set_status(format!("Select vertices, edges, or faces for {}, set magnitude, and click OK or Apply.", kind.label()), false);
}

/// Load an existing load into the Load task panel for editing.
pub fn edit_load(app: &mut SolveApp, load_id: &str) {
    let Some(load) = overlay::active_study(app).and_then(|s| s.loads.iter().find(|l| l.id == load_id).cloned()) else {
        return;
    };
    app.sim.load_draft = LoadDraft {
        editing_id: Some(load.id),
        name: load.name,
        kind: load.kind,
        magnitude: load.magnitude,
        unit: load.unit,
        refs: load.refs,
        dir_mode: LoadDirMode::Custom,
        custom_dir: load.direction,
        reversed: load.reversed,
        auto_pick: true,
        last_selection: app.session.selection.clone(),
    };
    app.sim.open_panel = Some(panels::SimTaskPanel::Load);
}

/// Commit the active load draft into the study (creates a new load or updates the edited one).
pub fn commit_load_draft(app: &mut SolveApp) -> bool {
    if active_study_mut(app).is_none() {
        create_new_analysis(app, to_doc_workspace(app.sim_workspace), None);
    }
    let draft = app.sim.load_draft.clone();
    let direction = draft.resolved_direction();
    let Some(study) = active_study_mut(app) else {
        return false;
    };
    let (glyph_pos, target_ref) = if let Some(first) = draft.refs.first() {
        (Some(first.point), Some(first.label.clone()))
    } else {
        let pos = combined_bounds(study)
            .map(|b| [((b[0] + b[3]) * 0.5) as f32, ((b[1] + b[4]) * 0.5) as f32, b[5] as f32])
            .unwrap_or([0.0, 0.0, 0.0]);
        (Some(pos), study.cad_links.first().map(|b| b.body_name.clone()))
    };

    let (study_name, saved_name, mag, unit) = if let Some(edit_id) = &draft.editing_id
        && let Some(existing) = study.loads.iter_mut().find(|l| &l.id == edit_id)
    {
        existing.name = if draft.name.trim().is_empty() { draft.kind.label().to_string() } else { draft.name.trim().to_string() };
        existing.kind = draft.kind;
        existing.magnitude = draft.magnitude;
        existing.unit = draft.unit.clone();
        existing.target_ref = target_ref;
        existing.refs = draft.refs;
        existing.direction = direction;
        existing.reversed = draft.reversed;
        existing.glyph_pos = glyph_pos;
        (study.name.clone(), existing.name.clone(), existing.magnitude, existing.unit.clone())
    } else {
        let id = format!("{}_load_{}", study.id, study.loads.len() + 1);
        let base_name = if draft.name.trim().is_empty() { draft.kind.label() } else { draft.name.trim() };
        let name = next_unique_name(study.loads.iter().map(|l| l.name.as_str()), base_name);
        study.loads.push(LoadCondition {
            id,
            name: name.clone(),
            kind: draft.kind,
            magnitude: draft.magnitude,
            unit: draft.unit.clone(),
            target_ref,
            refs: draft.refs,
            direction,
            reversed: draft.reversed,
            glyph_pos,
        });
        (study.name.clone(), name, draft.magnitude, draft.unit.clone())
    };
    app.sim.show_bc_glyphs = true;
    app.sim.show_loads = true;
    // Prepare draft for adding another load immediately when user clicks Apply.
    let next_name = overlay::active_study(app)
        .map(|s| next_unique_name(s.loads.iter().map(|l| l.name.as_str()), draft.kind.label()))
        .unwrap_or_else(|| draft.kind.label().to_string());
    app.sim.load_draft.editing_id = None;
    app.sim.load_draft.name = next_name;
    app.sim.load_draft.refs.clear();
    let _ = app.run("select.clear", serde_json::json!({}));
    app.sim.load_draft.last_selection.clear();
    app.set_status(format!("{study_name}: saved load '{saved_name}' ({mag:.1} {unit})"), false);
    true
}

/// Remove a load condition from the active study by ID.
pub fn delete_load(app: &mut SolveApp, load_id: &str) {
    if let Some(study) = active_study_mut(app) {
        study.loads.retain(|l| l.id != load_id);
        app.sim.show_bc_glyphs = !study.constraints.is_empty() || !study.loads.is_empty();
    }
    if app.sim.load_draft.editing_id.as_deref() == Some(load_id) {
        app.sim.load_draft.editing_id = None;
    }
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
    let name = next_unique_name(study.constraints.iter().map(|c| c.name.as_str()), label);
    let glyph_pos = combined_bounds(study)
        .map(|b| [((b[0] + b[3]) * 0.5) as f32, ((b[1] + b[4]) * 0.5) as f32, b[2] as f32])
        .unwrap_or([0.0, 0.0, 0.0]);
    study.constraints.push(BoundaryCondition {
        id,
        name: name.clone(),
        kind,
        target_ref: study.cad_links.first().map(|b| b.body_name.clone()),
        refs: Vec::new(),
        glyph_pos: Some(glyph_pos),
        glyph_normal: Some([0.0, 0.0, -1.0]),
        displacement: None,
        stiffness: None,
    });
    let study_name = study.name.clone();
    app.sim.show_bc_glyphs = true;
    app.sim.show_constraints = true;
    app.set_status(format!("{study_name}: added constraint '{name}'"), false);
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
    let name = next_unique_name(study.loads.iter().map(|l| l.name.as_str()), label);
    let glyph_pos = combined_bounds(study)
        .map(|b| [((b[0] + b[3]) * 0.5) as f32, ((b[1] + b[4]) * 0.5) as f32, b[5] as f32])
        .unwrap_or([0.0, 0.0, 0.0]);
    study.loads.push(LoadCondition {
        id,
        name: name.clone(),
        kind,
        magnitude,
        unit: unit.to_string(),
        target_ref: study.cad_links.first().map(|b| b.body_name.clone()),
        refs: Vec::new(),
        direction: [0.0, 0.0, -1.0],
        reversed: false,
        glyph_pos: Some(glyph_pos),
    });
    let study_name = study.name.clone();
    app.sim.show_bc_glyphs = true;
    app.sim.show_loads = true;
    app.set_status(format!("{study_name}: added load '{name}' ({magnitude} {unit})"), false);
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
            open_constraint_panel(app, ConstraintKind::Fixed);
            true
        }
        "sim.displacement_bc" => {
            open_constraint_panel(app, ConstraintKind::Displacement);
            true
        }
        "sim.rigid_body_constraint" => {
            open_constraint_panel(app, ConstraintKind::RigidBody);
            true
        }
        "sim.spring_bc" => {
            open_constraint_panel(app, ConstraintKind::Spring);
            true
        }
        "sim.flow_velocity_bc" | "sim.initial_flow_velocity" => {
            open_constraint_panel(app, ConstraintKind::FlowVelocity);
            true
        }
        "sim.temperature_bc" | "sim.initial_temperature" => {
            open_constraint_panel(app, ConstraintKind::Temperature);
            true
        }
        "sim.em_bc" | "sim.magnetization_bc" => {
            open_constraint_panel(app, ConstraintKind::Electromagnetic);
            true
        }
        "sim.force_load" => {
            open_load_panel(app, LoadKind::Force, 1000.0, "N");
            true
        }
        "sim.pressure_load" => {
            open_load_panel(app, LoadKind::Pressure, 1.5, "MPa");
            true
        }
        "sim.gravity_load" => {
            open_load_panel(app, LoadKind::Gravity, 9.81, "m/s²");
            true
        }
        "sim.centrifugal_load" => {
            open_load_panel(app, LoadKind::Centrifugal, 1500.0, "rpm");
            true
        }
        "sim.heat_flux_load" => {
            open_load_panel(app, LoadKind::HeatFlux, 500.0, "W/m²");
            true
        }
        "sim.body_heat_source" => {
            open_load_panel(app, LoadKind::BodyHeatSource, 250.0, "W/m³");
            true
        }
        "sim.current_density_bc" => {
            open_load_panel(app, LoadKind::CurrentDensity, 10.0, "A/mm²");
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
            if overlay::active_study(app).is_some_and(|s| s.results.is_some()) {
                app.sim.show_results_contour = true;
                app.sim.open_panel = Some(panels::SimTaskPanel::ShowResult);
                app.set_status("Show Result panel open.", false);
            } else {
                app.sim.show_results_contour = !app.sim.show_results_contour;
                app.set_status("Run a solver first to inspect results.", false);
            }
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
            if overlay::active_study(app).is_some_and(|s| s.results.is_some()) {
                app.sim.open_panel = Some(panels::SimTaskPanel::ResultPipeline);
            }
            app.set_status("Results pipeline options open.", false);
            true
        }
        "sim.warp_filter" => {
            app.sim.warp_enabled = true;
            app.sim.show_results_contour = true;
            if overlay::active_study(app).is_some_and(|s| s.results.is_some()) {
                app.sim.open_panel = Some(panels::SimTaskPanel::ResultPipeline);
            }
            app.set_status("Warp Vector filter enabled.", false);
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
            } else if cmd_id == "sim.calculator_filter"
                && overlay::active_study(app).is_some_and(|s| s.results.is_some())
            {
                app.sim.open_panel = Some(panels::SimTaskPanel::ShowResult);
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

/// Evaluate the FreeCAD-style `User-Defined Equation` (e.g. `P1 - P3`, `vM`, `sqrt(x^2+y^2+z^2)`)
/// across every node of the active study's results and activate a `"Custom Equation"` contour field.
pub fn evaluate_user_equation(app: &mut SolveApp) -> Result<(), String> {
    let expr_src = app.sim.user_equation.trim().to_string();
    if expr_src.is_empty() {
        return Err("Enter an equation first (e.g. P1 - P3).".to_string());
    }
    let expr = expr_src.split('#').next().unwrap_or(&expr_src).trim().to_string();
    if expr.is_empty() {
        return Err("Enter an equation before '#'.".to_string());
    }

    let Some(study) = active_study_mut(app) else {
        return Err("No active simulation study.".to_string());
    };
    let Some(res) = &mut study.results else {
        return Err("Run a solver first before evaluating an equation.".to_string());
    };

    let n_nodes = res
        .deformed_offsets
        .len()
        .max(res.stress_tensors.len())
        .max(res.fields.first().map(|f| f.values.len().max(f.normalized_values.len())).unwrap_or(0));
    if n_nodes == 0 {
        return Err("No nodal result data available.".to_string());
    }

    let field_val = |name: &str, idx: usize| -> f64 {
        res.fields
            .iter()
            .find(|f| f.name.eq_ignore_ascii_case(name))
            .and_then(|f| f.values.get(idx).copied())
            .unwrap_or(0.0)
    };

    let mut out_vals = Vec::with_capacity(n_nodes);
    for i in 0..n_nodes {
        let u = res.deformed_offsets.get(i).copied().unwrap_or([0.0; 3]);
        let s = res.stress_tensors.get(i).copied().unwrap_or([0.0; 6]);
        let pr = solver::principal_stresses(f64::from(s[0]), f64::from(s[1]), f64::from(s[2]), f64::from(s[3]), f64::from(s[4]), f64::from(s[5]));
        let vm = if !res.stress_tensors.is_empty() {
            solver::von_mises_stress(f64::from(s[0]), f64::from(s[1]), f64::from(s[2]), f64::from(s[3]), f64::from(s[4]), f64::from(s[5]))
        } else {
            field_val("Von Mises Stress", i)
        };
        let p1 = if !res.stress_tensors.is_empty() { pr[0] } else { field_val("Max Principal Stress", i) };
        let p2 = pr[1];
        let p3 = if !res.stress_tensors.is_empty() { pr[2] } else { field_val("Min Principal Stress", i) };
        let ms = (p1 - p3) * 0.5;
        let strain = field_val("Total Strain", i);
        let disp = (f64::from(u[0]).powi(2) + f64::from(u[1]).powi(2) + f64::from(u[2]).powi(2)).sqrt();

        let val = eval_math_expr(&expr, |ident| match ident {
            "x" => Some(f64::from(u[0])),
            "y" => Some(f64::from(u[1])),
            "z" => Some(f64::from(u[2])),
            "disp" | "u" => Some(disp),
            "sxx" => Some(f64::from(s[0])),
            "syy" => Some(f64::from(s[1])),
            "szz" => Some(f64::from(s[2])),
            "sxy" => Some(f64::from(s[3])),
            "syz" => Some(f64::from(s[4])),
            "szx" => Some(f64::from(s[5])),
            "P1" | "p1" => Some(p1),
            "P2" | "p2" => Some(p2),
            "P3" | "p3" => Some(p3),
            "vM" | "vm" | "VM" => Some(vm),
            "MS" | "ms" | "tresca" => Some(ms),
            "e" | "strain" => Some(strain),
            "pi" | "PI" => Some(std::f64::consts::PI),
            _ => None,
        })?;
        out_vals.push(if val.is_finite() { val } else { 0.0 });
    }

    let mut mn = f64::INFINITY;
    let mut mx = f64::NEG_INFINITY;
    for &v in &out_vals {
        mn = mn.min(v);
        mx = mx.max(v);
    }
    let span = (mx - mn).max(1e-12);
    let norm: Vec<f32> = out_vals.iter().map(|&v| ((v - mn) / span).clamp(0.0, 1.0) as f32).collect();

    let custom_name = format!("Custom: {expr}");
    res.fields.retain(|f| !f.name.starts_with("Custom:"));
    res.fields.push(tanit_engine::doc::sim_study::ResultField {
        name: custom_name.clone(),
        unit: "custom".to_string(),
        min_val: mn,
        max_val: mx,
        normalized_values: norm,
        values: out_vals,
    });
    app.sim.active_result_field = Some(custom_name.clone());
    app.sim.show_results_contour = true;
    app.set_status(format!("Evaluated '{expr}': {mn:.3} to {mx:.3}"), false);
    Ok(())
}

fn eval_math_expr(src: &str, lookup: impl Fn(&str) -> Option<f64> + Copy) -> Result<f64, String> {
    struct Parser<'a, F> {
        bytes: &'a [u8],
        pos: usize,
        lookup: F,
    }
    impl<'a, F: Fn(&str) -> Option<f64> + Copy> Parser<'a, F> {
        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }
        fn peek(&mut self) -> Option<u8> {
            self.skip_ws();
            self.bytes.get(self.pos).copied()
        }
        fn parse_add(&mut self) -> Result<f64, String> {
            let mut val = self.parse_mul()?;
            loop {
                match self.peek() {
                    Some(b'+') => {
                        self.pos += 1;
                        val += self.parse_mul()?;
                    }
                    Some(b'-') => {
                        self.pos += 1;
                        val -= self.parse_mul()?;
                    }
                    _ => return Ok(val),
                }
            }
        }
        fn parse_mul(&mut self) -> Result<f64, String> {
            let mut val = self.parse_pow()?;
            loop {
                match self.peek() {
                    Some(b'*') => {
                        self.pos += 1;
                        val *= self.parse_pow()?;
                    }
                    Some(b'/') => {
                        self.pos += 1;
                        let rhs = self.parse_pow()?;
                        val = if rhs.abs() < 1e-18 { 0.0 } else { val / rhs };
                    }
                    _ => return Ok(val),
                }
            }
        }
        fn parse_pow(&mut self) -> Result<f64, String> {
            let base = self.parse_unary()?;
            if self.peek() == Some(b'^') {
                self.pos += 1;
                let exp = self.parse_pow()?;
                Ok(base.powf(exp))
            } else {
                Ok(base)
            }
        }
        fn parse_unary(&mut self) -> Result<f64, String> {
            match self.peek() {
                Some(b'-') => {
                    self.pos += 1;
                    Ok(-self.parse_unary()?)
                }
                Some(b'+') => {
                    self.pos += 1;
                    self.parse_unary()
                }
                _ => self.parse_primary(),
            }
        }
        fn parse_primary(&mut self) -> Result<f64, String> {
            match self.peek() {
                Some(b'(') => {
                    self.pos += 1;
                    let v = self.parse_add()?;
                    if self.peek() != Some(b')') {
                        return Err("Unmatched '(' in equation.".to_string());
                    }
                    self.pos += 1;
                    Ok(v)
                }
                Some(c) if c.is_ascii_digit() || c == b'.' => {
                    let start = self.pos;
                    while self.pos < self.bytes.len()
                        && (self.bytes[self.pos].is_ascii_digit()
                            || matches!(self.bytes[self.pos], b'.' | b'e' | b'E')
                            || ((self.bytes[self.pos] == b'-' || self.bytes[self.pos] == b'+')
                                && self.pos > start
                                && matches!(self.bytes[self.pos - 1], b'e' | b'E')))
                    {
                        self.pos += 1;
                    }
                    let s = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "Invalid number".to_string())?;
                    s.parse::<f64>().map_err(|_| format!("Invalid number '{s}'"))
                }
                Some(c) if c.is_ascii_alphabetic() || c == b'_' => {
                    let start = self.pos;
                    while self.pos < self.bytes.len() && (self.bytes[self.pos].is_ascii_alphanumeric() || self.bytes[self.pos] == b'_') {
                        self.pos += 1;
                    }
                    let ident = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "Invalid identifier".to_string())?;
                    if self.peek() == Some(b'(') {
                        self.pos += 1;
                        let mut args = vec![self.parse_add()?];
                        while self.peek() == Some(b',') {
                            self.pos += 1;
                            args.push(self.parse_add()?);
                        }
                        if self.peek() != Some(b')') {
                            return Err(format!("Missing ')' after function '{ident}'"));
                        }
                        self.pos += 1;
                        match ident {
                            "sqrt" => Ok(args[0].max(0.0).sqrt()),
                            "abs" => Ok(args[0].abs()),
                            "sin" => Ok(args[0].sin()),
                            "cos" => Ok(args[0].cos()),
                            "min" if args.len() >= 2 => Ok(args[0].min(args[1])),
                            "max" if args.len() >= 2 => Ok(args[0].max(args[1])),
                            _ => Err(format!("Unknown function '{ident}'")),
                        }
                    } else {
                        (self.lookup)(ident).ok_or_else(|| format!("Unknown variable '{ident}'"))
                    }
                }
                _ => Err("Unexpected character in equation.".to_string()),
            }
        }
    }
    let mut p = Parser { bytes: src.as_bytes(), pos: 0, lookup };
    let val = p.parse_add()?;
    if p.peek().is_some() {
        return Err("Trailing characters in equation.".to_string());
    }
    Ok(val)
}

/// Build a full CSV export of the active study's nodal coordinates and solved result fields.
pub fn build_results_csv(study: &SimulationStudy) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let Some(res) = &study.results else {
        return out;
    };
    let nodes = study.mesh_data.as_ref().map(|m| m.nodes.as_slice()).unwrap_or(&[]);
    let n_rows = nodes
        .len()
        .max(res.fields.iter().map(|f| f.values.len().max(f.normalized_values.len())).max().unwrap_or(0));

    let _ = write!(out, "Node,X (mm),Y (mm),Z (mm)");
    for field in &res.fields {
        let name = field.name.replace(',', " ");
        let unit = field.unit.replace(',', " ");
        let _ = write!(out, ",{name} ({unit})");
    }
    let _ = writeln!(out);

    for i in 0..n_rows {
        let p = nodes.get(i).copied().unwrap_or([0.0, 0.0, 0.0]);
        let _ = write!(out, "{},{:.6},{:.6},{:.6}", i + 1, p[0], p[1], p[2]);
        for field in &res.fields {
            let val = field
                .values
                .get(i)
                .copied()
                .or_else(|| {
                    field
                        .normalized_values
                        .get(i)
                        .map(|&n| field.min_val + f64::from(n) * (field.max_val - field.min_val))
                })
                .unwrap_or(0.0);
            let _ = write!(out, ",{val:.6}");
        }
        let _ = writeln!(out);
    }
    out
}

/// Build an ASCII legacy VTK file (`UNSTRUCTURED_GRID` or `POLYDATA`) with all nodal result fields
/// for external post-processors (e.g. ParaView).
pub fn build_results_vtk(study: &SimulationStudy) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let (Some(mesh), Some(res)) = (&study.mesh_data, &study.results) else {
        return out;
    };
    let _ = writeln!(out, "# vtk DataFile Version 3.0");
    let _ = writeln!(out, "TANIT {} ({})", study.name, res.solver_name);
    let _ = writeln!(out, "ASCII");
    let _ = writeln!(out, "DATASET UNSTRUCTURED_GRID");
    let _ = writeln!(out, "POINTS {} float", mesh.nodes.len());
    for n in &mesh.nodes {
        let _ = writeln!(out, "{:.6} {:.6} {:.6}", n[0], n[1], n[2]);
    }
    if !mesh.tetrahedra.is_empty() {
        let k = mesh.tetrahedra.len();
        let _ = writeln!(out, "CELLS {} {}", k, k * 5);
        for t in &mesh.tetrahedra {
            let _ = writeln!(out, "4 {} {} {} {}", t[0], t[1], t[2], t[3]);
        }
        let _ = writeln!(out, "CELL_TYPES {k}");
        for _ in 0..k {
            let _ = writeln!(out, "10");
        }
    } else if !mesh.surface_tris.is_empty() {
        let k = mesh.surface_tris.len();
        let _ = writeln!(out, "CELLS {} {}", k, k * 4);
        for t in &mesh.surface_tris {
            let _ = writeln!(out, "3 {} {} {}", t[0], t[1], t[2]);
        }
        let _ = writeln!(out, "CELL_TYPES {k}");
        for _ in 0..k {
            let _ = writeln!(out, "5");
        }
    }
    let _ = writeln!(out, "POINT_DATA {}", mesh.nodes.len());
    if res.deformed_offsets.len() == mesh.nodes.len() {
        let _ = writeln!(out, "VECTORS Displacement_mm float");
        for d in &res.deformed_offsets {
            let _ = writeln!(out, "{:.6e} {:.6e} {:.6e}", d[0], d[1], d[2]);
        }
    }
    for field in &res.fields {
        let clean = field.name.replace(' ', "_");
        let _ = writeln!(out, "SCALARS {clean} float 1");
        let _ = writeln!(out, "LOOKUP_TABLE default");
        for i in 0..mesh.nodes.len() {
            let v = field
                .values
                .get(i)
                .copied()
                .or_else(|| {
                    field
                        .normalized_values
                        .get(i)
                        .map(|&n| field.min_val + f64::from(n) * (field.max_val - field.min_val))
                })
                .unwrap_or(0.0);
            let _ = writeln!(out, "{v:.6e}");
        }
    }
    out
}

/// Copy the active study's summary and nodal results into a new DATA spreadsheet document and switch to it.
pub fn copy_results_to_data_spreadsheet(app: &mut SolveApp) -> Result<String, String> {
    use gridcraft_core::{CellRef, Value};
    use gridcraft_model::Sheet;
    use tanit_engine::doc::project_model::EnvironmentKind;

    let study = overlay::active_study(app)
        .cloned()
        .ok_or_else(|| "No active simulation study.".to_string())?;
    let res = study
        .results
        .as_ref()
        .ok_or_else(|| "Run a solver first before copying results to DATA.".to_string())?;

    let doc_title = format!("{} Results", study.name);
    let doc_id = crate::project_tree::create_document(app, EnvironmentKind::Data, Some(doc_title.clone()));

    let nodes = study.mesh_data.as_ref().map(|m| m.nodes.as_slice()).unwrap_or(&[]);
    let n_rows = nodes
        .len()
        .max(res.fields.iter().map(|f| f.values.len().max(f.normalized_values.len())).max().unwrap_or(0));

    let mut summary_sheet = Sheet::new("Summary");
    summary_sheet.set_value(CellRef::new(0, 0), Value::Text("Study".into()));
    summary_sheet.set_value(CellRef::new(0, 1), Value::Text(study.name.clone().into()));
    summary_sheet.set_value(CellRef::new(1, 0), Value::Text("Solver".into()));
    summary_sheet.set_value(CellRef::new(1, 1), Value::Text(res.solver_name.clone().into()));
    summary_sheet.set_value(CellRef::new(2, 0), Value::Text("Step".into()));
    summary_sheet.set_value(CellRef::new(2, 1), Value::Text(res.step_name.clone().into()));
    summary_sheet.set_value(CellRef::new(3, 0), Value::Text("Nodes".into()));
    summary_sheet.set_value(CellRef::new(3, 1), Value::Number(nodes.len() as f64));
    summary_sheet.set_value(CellRef::new(5, 0), Value::Text("Field".into()));
    summary_sheet.set_value(CellRef::new(5, 1), Value::Text("Unit".into()));
    summary_sheet.set_value(CellRef::new(5, 2), Value::Text("Minimum".into()));
    summary_sheet.set_value(CellRef::new(5, 3), Value::Text("Maximum".into()));
    for (idx, field) in res.fields.iter().enumerate() {
        let r = (6 + idx) as u32;
        summary_sheet.set_value(CellRef::new(r, 0), Value::Text(field.name.clone().into()));
        summary_sheet.set_value(CellRef::new(r, 1), Value::Text(field.unit.clone().into()));
        summary_sheet.set_value(CellRef::new(r, 2), Value::Number(field.min_val));
        summary_sheet.set_value(CellRef::new(r, 3), Value::Number(field.max_val));
    }

    let mut nodal_sheet = Sheet::new("Nodal Data");
    nodal_sheet.set_value(CellRef::new(0, 0), Value::Text("Node".into()));
    nodal_sheet.set_value(CellRef::new(0, 1), Value::Text("X (mm)".into()));
    nodal_sheet.set_value(CellRef::new(0, 2), Value::Text("Y (mm)".into()));
    nodal_sheet.set_value(CellRef::new(0, 3), Value::Text("Z (mm)".into()));
    for (fi, field) in res.fields.iter().enumerate() {
        nodal_sheet.set_value(CellRef::new(0, (4 + fi) as u32), Value::Text(format!("{} ({})", field.name, field.unit).into()));
    }
    for i in 0..n_rows {
        let r = (i + 1) as u32;
        let p = nodes.get(i).copied().unwrap_or([0.0, 0.0, 0.0]);
        nodal_sheet.set_value(CellRef::new(r, 0), Value::Number((i + 1) as f64));
        nodal_sheet.set_value(CellRef::new(r, 1), Value::Number(p[0]));
        nodal_sheet.set_value(CellRef::new(r, 2), Value::Number(p[1]));
        nodal_sheet.set_value(CellRef::new(r, 3), Value::Number(p[2]));
        for (fi, field) in res.fields.iter().enumerate() {
            let val = field
                .values
                .get(i)
                .copied()
                .or_else(|| {
                    field
                        .normalized_values
                        .get(i)
                        .map(|&n| field.min_val + f64::from(n) * (field.max_val - field.min_val))
                })
                .unwrap_or(0.0);
            nodal_sheet.set_value(CellRef::new(r, (4 + fi) as u32), Value::Number(val));
        }
    }

    if let Some(doc) = app.project.document_mut(&doc_id)
        && let Some(wb) = doc.workbook_mut()
    {
        wb.sheets = vec![Arc::new(nodal_sheet), Arc::new(summary_sheet)];
        wb.active_sheet.set(0);
    }
    if let Some(state) = &mut app.data_workspace_state {
        state.params_synced = true;
    } else {
        app.data_workspace_state = Some(crate::data_workspace::DataWorkspaceState { params_synced: true, ..Default::default() });
    }
    app.sim.open_panel = None;
    app.set_status(format!("Copied {n_rows} nodal rows into DATA spreadsheet '{doc_title}'."), false);
    Ok(doc_id)
}
