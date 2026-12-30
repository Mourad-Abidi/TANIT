//! Dynamic simulation study schema and Browser tree builder.
//!
//! Replaces the legacy static `SIM1` mockup folders with a state-driven
//! [`SimulationStudy`] model supporting all six physics workspaces.

use serde::{Deserialize, Serialize};

use crate::project_model::{ProjectNodeKind, ProjectTreeNode};

/// Physics workspace for a [`SimulationStudy`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimWorkspace {
    #[default]
    StructuralFEM,
    CFD,
    Thermal,
    Electromagnetic,
    Multiphysics,
    PostProcessing,
}

impl SimWorkspace {
    /// Stable string key matching `ui-egui::workspace::SimWorkspace`.
    pub fn key(self) -> &'static str {
        match self {
            Self::StructuralFEM => "structural",
            Self::CFD => "cfd",
            Self::Thermal => "thermal",
            Self::Electromagnetic => "em",
            Self::Multiphysics => "multiphysics",
            Self::PostProcessing => "post",
        }
    }

    /// Parse a workspace key.
    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "structural" | "structural_fem" | "fem" => Some(Self::StructuralFEM),
            "cfd" | "fluid" => Some(Self::CFD),
            "thermal" => Some(Self::Thermal),
            "em" | "electromagnetic" => Some(Self::Electromagnetic),
            "multiphysics" | "coupled" => Some(Self::Multiphysics),
            "post" | "post_processing" => Some(Self::PostProcessing),
            _ => None,
        }
    }

    /// Human-readable workspace label.
    pub fn label(self) -> &'static str {
        match self {
            Self::StructuralFEM => "Structural (FEM)",
            Self::CFD => "CFD (Fluid)",
            Self::Thermal => "Thermal",
            Self::Electromagnetic => "EM (Electromagnetic)",
            Self::Multiphysics => "Multiphysics / Coupled",
            Self::PostProcessing => "Post / Results & Mesh Utilities",
        }
    }

    /// Default sub-type label for this workspace.
    pub fn default_sub_type(self) -> Option<&'static str> {
        match self {
            Self::StructuralFEM => Some(StructuralSubType::StaticStress.label()),
            Self::CFD => Some("Incompressible Flow"),
            Self::Thermal => Some("Steady Heat Transfer"),
            Self::Electromagnetic => Some("Electrostatic"),
            Self::Multiphysics => Some("Coupled"),
            Self::PostProcessing => None,
        }
    }
}

/// Structural FEM analysis sub-types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StructuralSubType {
    #[default]
    StaticStress,
    ModalFrequency,
    LinearBuckling,
    NonlinearStatic,
}

impl StructuralSubType {
    pub const ALL: [Self; 4] = [Self::StaticStress, Self::ModalFrequency, Self::LinearBuckling, Self::NonlinearStatic];

    pub fn label(self) -> &'static str {
        match self {
            Self::StaticStress => "Static",
            Self::ModalFrequency => "Modal Frequency",
            Self::LinearBuckling => "Linear Buckling",
            Self::NonlinearStatic => "Nonlinear Static",
        }
    }

    pub fn step_label(self) -> &'static str {
        match self {
            Self::StaticStress => "Step 1: Static",
            Self::ModalFrequency => "Step 1: Modal",
            Self::LinearBuckling => "Step 1: Buckling",
            Self::NonlinearStatic => "Step 1: Nonlinear Static",
        }
    }
}

/// Lifecycle status of a [`SimulationStudy`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudyStatus {
    #[default]
    Draft,
    ReadyToMesh,
    Meshed,
    Solving,
    Solved,
    DirtyGeometry,
}

impl StudyStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::ReadyToMesh => "Ready to Mesh",
            Self::Meshed => "Meshed",
            Self::Solving => "Solving",
            Self::Solved => "Solved",
            Self::DirtyGeometry => "Out of Date",
        }
    }
}

/// Reference to a visible CAD body without duplicating its B-Rep geometry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CadBodyLink {
    pub body_id: String,
    pub body_name: String,
    #[serde(default)]
    pub material_id: Option<String>,
    #[serde(default)]
    pub is_dirty: bool,
    /// Optional world-space bounding box `[min_x, min_y, min_z, max_x, max_y, max_z]` for
    /// lightweight mesh wireframe generation and viewport overlays.
    #[serde(default)]
    pub bounds: Option<[f64; 6]>,
}

/// Material assignment stored inside a study.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MaterialAssignment {
    pub id: String,
    pub name: String,
    /// Young's modulus in MPa (structural).
    #[serde(default = "default_youngs_modulus_mpa")]
    pub youngs_modulus_mpa: f64,
    /// Poisson's ratio.
    #[serde(default = "default_poissons_ratio")]
    pub poissons_ratio: f64,
    /// Density in kg/m³.
    #[serde(default = "default_density_kg_m3")]
    pub density_kg_m3: f64,
    /// Yield strength in MPa.
    #[serde(default)]
    pub yield_strength_mpa: f64,
    /// Thermal conductivity in W/m·K.
    #[serde(default)]
    pub thermal_conductivity_w_mk: f64,
    /// Thermal expansion coefficient in µm/m·K.
    #[serde(default)]
    pub expansion_coefficient_um_mk: f64,
    /// Reference temperature in K.
    #[serde(default = "default_ref_temp_k")]
    pub reference_temperature_k: f64,
    /// Specific heat capacity in J/kg·K.
    #[serde(default)]
    pub specific_heat_capacity_j_kgk: f64,
    /// Linked CAD body IDs using this material.
    #[serde(default)]
    pub target_body_ids: Vec<String>,
}

fn default_ref_temp_k() -> f64 {
    293.15
}

fn default_youngs_modulus_mpa() -> f64 {
    210_000.0
}

fn default_poissons_ratio() -> f64 {
    0.3
}

fn default_density_kg_m3() -> f64 {
    7_850.0
}

/// Beam/shell/1D fluid section definition (hidden in tree unless non-empty).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SectionDefinition {
    pub id: String,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub thickness_mm: Option<f64>,
}

/// Local mesh refinement rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocalRefinement {
    pub target: String,
    pub size_mm: f64,
}

/// Generated finite element mesh metadata, topology, and wireframe overlay buffer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimMesh {
    pub node_count: usize,
    pub element_count: usize,
    #[serde(default = "default_element_size")]
    pub element_size: f64,
    #[serde(default)]
    pub backend: String,
    /// 3D node coordinates `[x, y, z]` (0-based; solver writers emit 1-based IDs).
    #[serde(default)]
    pub nodes: Vec<[f64; 3]>,
    /// Linear tetrahedral element connectivity (0-based node indices `[n0, n1, n2, n3]`).
    #[serde(default)]
    pub tetrahedra: Vec<[usize; 4]>,
    /// Surface triangle connectivity (0-based node indices `[n0, n1, n2]`).
    #[serde(default)]
    pub surface_tris: Vec<[usize; 3]>,
    /// Wireframe edge segments `[x0, y0, z0, x1, y1, z1]` for viewport overlay rendering.
    #[serde(default)]
    pub wireframe_segments: Vec<[f32; 6]>,
    #[serde(default)]
    pub is_dirty: bool,
}

fn default_element_size() -> f64 {
    5.0
}

/// Boundary condition kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConstraintKind {
    #[default]
    Fixed,
    Pin,
    Roller,
    Displacement,
    RigidBody,
    Spring,
    FlowVelocity,
    Temperature,
    Electromagnetic,
}

impl ConstraintKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fixed => "Fixed",
            Self::Pin => "Pin",
            Self::Roller => "Roller",
            Self::Displacement => "Displacement",
            Self::RigidBody => "Rigid Body",
            Self::Spring => "Spring",
            Self::FlowVelocity => "Flow Velocity BC",
            Self::Temperature => "Temperature BC",
            Self::Electromagnetic => "EM BC",
        }
    }
}

/// Topology kind for a simulation geometry reference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimGeomKind {
    Vertex,
    Edge,
    #[default]
    Face,
    Body,
}

impl SimGeomKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vertex => "Vertex",
            Self::Edge => "Edge",
            Self::Face => "Face",
            Self::Body => "Body",
        }
    }
}

/// Geometry reference (vertex, edge, face, or body) attached to a constraint or load,
/// with sampled world-space anchor points and outward normal for distributed 3D glyph rendering.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SimGeomRef {
    pub kind: SimGeomKind,
    pub body_name: String,
    #[serde(default)]
    pub index: usize,
    pub label: String,
    #[serde(default)]
    pub point: [f32; 3],
    #[serde(default = "default_up_normal")]
    pub normal: [f32; 3],
    /// Distributed anchor points across the vertex/edge/face for multi-symbol rendering.
    #[serde(default)]
    pub samples: Vec<[f32; 3]>,
    /// Exact face triangles in world space for accurate mesh node matching in solver decks.
    #[serde(default)]
    pub support_tris: Vec<[[f32; 3]; 3]>,
    /// Exact edge polyline points in world space for accurate mesh node matching in solver decks.
    #[serde(default)]
    pub support_polyline: Vec<[f32; 3]>,
}

fn default_up_normal() -> [f32; 3] {
    [0.0, 0.0, 1.0]
}

/// Boundary condition assigned to one or more target vertices/edges/faces/bodies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoundaryCondition {
    pub id: String,
    pub name: String,
    pub kind: ConstraintKind,
    #[serde(default)]
    pub target_ref: Option<String>,
    /// Selected geometry references (vertices, edges, faces, bodies).
    #[serde(default)]
    pub refs: Vec<SimGeomRef>,
    /// Optional anchor point in world coordinates for viewport glyph rendering.
    #[serde(default)]
    pub glyph_pos: Option<[f32; 3]>,
    /// Optional outward normal direction for orienting constraint symbols.
    #[serde(default)]
    pub glyph_normal: Option<[f32; 3]>,
    /// Optional prescribed displacement `[dx, dy, dz]` in mm (for `Displacement`).
    #[serde(default)]
    pub displacement: Option<[f64; 3]>,
    /// Optional spring stiffness in N/mm (for `Spring`).
    #[serde(default)]
    pub stiffness: Option<f64>,
}

/// Load condition kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoadKind {
    #[default]
    Force,
    Pressure,
    Gravity,
    Centrifugal,
    HeatFlux,
    BodyHeatSource,
    CurrentDensity,
}

impl LoadKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Force => "Force",
            Self::Pressure => "Pressure",
            Self::Gravity => "Gravity",
            Self::Centrifugal => "Centrifugal",
            Self::HeatFlux => "Heat Flux",
            Self::BodyHeatSource => "Body Heat Source",
            Self::CurrentDensity => "Current Density",
        }
    }
}

/// Load applied to one or more target vertices/edges/faces/bodies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoadCondition {
    pub id: String,
    pub name: String,
    pub kind: LoadKind,
    pub magnitude: f64,
    pub unit: String,
    #[serde(default)]
    pub target_ref: Option<String>,
    /// Selected geometry references (vertices, edges, faces, bodies).
    #[serde(default)]
    pub refs: Vec<SimGeomRef>,
    #[serde(default)]
    pub direction: [f32; 3],
    #[serde(default)]
    pub reversed: bool,
    #[serde(default)]
    pub glyph_pos: Option<[f32; 3]>,
}

/// Contact pair between two linked CAD bodies (shown when `cad_links.len() > 1` or non-empty).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContactPair {
    pub id: String,
    pub name: String,
    pub master_body_id: String,
    pub slave_body_id: String,
    pub contact_type: String,
}

/// Solver analysis step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnalysisStep {
    pub id: String,
    pub name: String,
    pub step_type: String,
}

/// Scalar nodal result field stored in [`SimResults`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResultField {
    pub name: String,
    pub unit: String,
    pub min_val: f64,
    pub max_val: f64,
    /// Optional normalized nodal values `[0.0..=1.0]` for vertex-color contour rendering.
    #[serde(default)]
    pub normalized_values: Vec<f32>,
    /// Raw un-normalized nodal values for histograms, readouts, and user-defined equations.
    #[serde(default)]
    pub values: Vec<f64>,
}

/// Solved simulation results for a study.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SimResults {
    pub step_name: String,
    #[serde(default)]
    pub solver_name: String,
    pub fields: Vec<ResultField>,
    pub min_val: f64,
    pub max_val: f64,
    pub unit: String,
    /// Nodal displacement vectors `[ux, uy, uz]` in mm for warped mesh display & animation.
    #[serde(default)]
    pub deformed_offsets: Vec<[f32; 3]>,
    /// Nodal Cauchy stress tensors `[sxx, syy, szz, sxy, syz, szx]` in MPa for custom equations.
    #[serde(default)]
    pub stress_tensors: Vec<[f32; 6]>,
    /// Solver input deck text (`.inp`, `.bdf`, etc.) for inspection.
    #[serde(default)]
    pub inp_text: String,
    /// Solver `.dat` report / console output text for inspection.
    #[serde(default)]
    pub dat_text: String,
    #[serde(default)]
    pub is_dirty: bool,
}

/// Complete state of a single simulation study (`SIM1`, `SIM2`, ...).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SimulationStudy {
    pub id: String,
    pub name: String,
    pub workspace: SimWorkspace,
    #[serde(default)]
    pub sub_type: Option<String>,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default)]
    pub status: StudyStatus,
    #[serde(default)]
    pub cad_links: Vec<CadBodyLink>,
    #[serde(default)]
    pub materials: Vec<MaterialAssignment>,
    #[serde(default)]
    pub sections: Vec<SectionDefinition>,
    #[serde(default)]
    pub mesh_data: Option<SimMesh>,
    #[serde(default)]
    pub constraints: Vec<BoundaryCondition>,
    #[serde(default)]
    pub loads: Vec<LoadCondition>,
    #[serde(default)]
    pub contacts: Vec<ContactPair>,
    #[serde(default)]
    pub steps: Vec<AnalysisStep>,
    #[serde(default)]
    pub results: Option<SimResults>,
}

impl SimulationStudy {
    /// Instantiate a new study for `workspace` and optional `sub_type`, linking all provided CAD
    /// bodies with unassigned materials and initializing workspace-appropriate defaults.
    pub fn new_for_workspace(id: String, name: String, workspace: SimWorkspace, sub_type: Option<String>, cad_links: Vec<CadBodyLink>) -> Self {
        let resolved_sub_type = sub_type.or_else(|| workspace.default_sub_type().map(ToOwned::to_owned));
        let steps = match workspace {
            SimWorkspace::StructuralFEM => {
                let step_name = match resolved_sub_type.as_deref() {
                    Some("Modal Frequency") => StructuralSubType::ModalFrequency.step_label(),
                    Some("Linear Buckling") => StructuralSubType::LinearBuckling.step_label(),
                    Some("Nonlinear Static") => StructuralSubType::NonlinearStatic.step_label(),
                    _ => StructuralSubType::StaticStress.step_label(),
                };
                vec![AnalysisStep { id: format!("{id}_step_1"), name: step_name.into(), step_type: "static".into() }]
            }
            SimWorkspace::CFD => vec![AnalysisStep { id: format!("{id}_step_1"), name: "Solver".into(), step_type: "cfd".into() }],
            SimWorkspace::Thermal => vec![AnalysisStep { id: format!("{id}_step_1"), name: "Solver".into(), step_type: "thermal".into() }],
            SimWorkspace::Electromagnetic => vec![AnalysisStep { id: format!("{id}_step_1"), name: "Solver".into(), step_type: "em".into() }],
            SimWorkspace::Multiphysics => vec![AnalysisStep { id: format!("{id}_step_1"), name: "Solver".into(), step_type: "coupled".into() }],
            SimWorkspace::PostProcessing => Vec::new(),
        };

        // Auto-populate a bonded contact placeholder when multiple CAD bodies are linked.
        let mut contacts = Vec::new();
        if cad_links.len() > 1
            && let (Some(first), Some(second)) = (cad_links.first(), cad_links.get(1))
        {
            contacts.push(ContactPair {
                id: format!("{id}_contact_1"),
                name: format!("Bonded: {} <-> {}", first.body_name, second.body_name),
                master_body_id: first.body_id.clone(),
                slave_body_id: second.body_id.clone(),
                contact_type: "Bonded".into(),
            });
        }

        Self {
            id,
            name,
            workspace,
            sub_type: resolved_sub_type,
            is_active: true,
            status: StudyStatus::Draft,
            cad_links,
            materials: Vec::new(),
            sections: Vec::new(),
            mesh_data: None,
            constraints: Vec::new(),
            loads: Vec::new(),
            contacts,
            steps,
            results: None,
        }
    }

    /// Returns true if any linked CAD body lacks a material assignment.
    pub fn has_unassigned_materials(&self) -> bool {
        self.cad_links.iter().any(|link| link.material_id.is_none())
    }

    /// Recompute `status` from the current study contents.
    pub fn refresh_status(&mut self) {
        if self.cad_links.iter().any(|l| l.is_dirty)
            || self.mesh_data.as_ref().is_some_and(|m| m.is_dirty)
            || self.results.as_ref().is_some_and(|r| r.is_dirty)
        {
            self.status = StudyStatus::DirtyGeometry;
        } else if self.results.is_some() {
            self.status = StudyStatus::Solved;
        } else if self.mesh_data.is_some() {
            self.status = StudyStatus::Meshed;
        } else if !self.materials.is_empty() && !self.cad_links.is_empty() {
            self.status = StudyStatus::ReadyToMesh;
        } else {
            self.status = StudyStatus::Draft;
        }
    }

    /// Assign a material to all currently linked CAD bodies in this study.
    pub fn assign_material(&mut self, mat: MaterialAssignment) {
        let mat_id = mat.id.clone();
        for link in &mut self.cad_links {
            link.material_id = Some(mat_id.clone());
        }
        if !self.materials.iter().any(|m| m.id == mat_id) {
            self.materials.push(mat);
        }
        self.refresh_status();
    }

    /// Mark mesh and results out of date after a linked CAD body is modified, while preserving
    /// materials, constraints, and loads intact.
    pub fn invalidate_for_cad_change(&mut self, changed_body_ids: &[String]) {
        let affects_study = changed_body_ids.is_empty()
            || self.cad_links.is_empty()
            || self.cad_links.iter().any(|l| changed_body_ids.contains(&l.body_id));
        if !affects_study {
            return;
        }
        for link in &mut self.cad_links {
            if changed_body_ids.is_empty() || changed_body_ids.contains(&link.body_id) {
                link.is_dirty = true;
            }
        }
        if let Some(mesh) = &mut self.mesh_data {
            mesh.is_dirty = true;
        }
        if let Some(results) = &mut self.results {
            results.is_dirty = true;
        }
        self.status = StudyStatus::DirtyGeometry;
    }

    /// Build the workspace-specific Browser tree child nodes under this study node.
    pub fn build_tree_children(&self, doc_id: &str, depth: usize) -> Vec<ProjectTreeNode> {
        let make_folder = |key: &str, label: &str, icon: &'static str, count: Option<usize>, children: Vec<ProjectTreeNode>, badge: Option<String>, locked: bool, dirty: bool| {
            ProjectTreeNode {
                key: format!("proj:doc:{doc_id}:study:{}:folder:{key}", self.id),
                label: label.to_string(),
                icon,
                depth,
                count,
                kind: ProjectNodeKind::SimFolder {
                    doc_id: doc_id.to_string(),
                    study_id: self.id.clone(),
                    folder_key: key.to_string(),
                    badge,
                    locked,
                    dirty,
                },
                children,
            }
        };
        let make_item = |folder_key: &str, idx: usize, label: String, icon: &'static str, badge: Option<String>| ProjectTreeNode {
            key: format!("proj:doc:{doc_id}:study:{}:folder:{folder_key}:item:{idx}", self.id),
            label,
            icon,
            depth: depth + 1,
            count: None,
            kind: ProjectNodeKind::SimItem {
                doc_id: doc_id.to_string(),
                study_id: self.id.clone(),
                folder_key: folder_key.to_string(),
                item_name: String::new(),
                badge,
            },
            children: Vec::new(),
        };

        let geom_children = self
            .cad_links
            .iter()
            .enumerate()
            .map(|(i, link)| {
                let badge = if link.is_dirty {
                    Some("Out of Date".to_string())
                } else if link.material_id.is_none() {
                    Some("Unassigned".to_string())
                } else {
                    None
                };
                make_item("geometry", i, link.body_name.clone(), "body", badge)
            })
            .collect::<Vec<_>>();

        let mat_children = self
            .materials
            .iter()
            .enumerate()
            .map(|(i, mat)| make_item("materials", i, mat.name.clone(), "solid-material", None))
            .collect::<Vec<_>>();

        let (mesh_badge, mesh_dirty) = match &self.mesh_data {
            Some(m) if m.is_dirty => (Some(format!("Out of Date ({} nodes, {} elements)", m.node_count, m.element_count)), true),
            Some(m) => (Some(format!("Meshed ({} nodes, {} elements)", m.node_count, m.element_count)), false),
            None => (Some("Not Generated".to_string()), false),
        };

        let (results_children, results_badge, results_locked, results_dirty) = match &self.results {
            Some(res) => {
                let solver_tag = if res.solver_name.is_empty() { "SIM" } else { res.solver_name.as_str() };
                let prefix = match solver_tag {
                    "CalculiX" => "CCX",
                    "Elmer" => "Elmer",
                    "Mystran" => "Mystran",
                    "Z88" => "Z88",
                    _ => "SIM",
                };
                let dirty_badge = res.is_dirty.then(|| "Out of Date".to_string());

                let field_items: Vec<ProjectTreeNode> = res
                    .fields
                    .iter()
                    .enumerate()
                    .map(|(i, field)| {
                        let label = format!("{} ({:.2}–{:.2} {})", field.name, field.min_val, field.max_val, field.unit);
                        ProjectTreeNode {
                            key: format!("proj:doc:{doc_id}:study:{}:folder:results:item:{i}", self.id),
                            label,
                            icon: "show-result",
                            depth: depth + 2,
                            count: None,
                            kind: ProjectNodeKind::SimItem {
                                doc_id: doc_id.to_string(),
                                study_id: self.id.clone(),
                                folder_key: "results".to_string(),
                                item_name: field.name.clone(),
                                badge: dirty_badge.clone(),
                            },
                            children: Vec::new(),
                        }
                    })
                    .collect();

                let mut ccx_children = vec![ProjectTreeNode {
                    key: format!("proj:doc:{doc_id}:study:{}:folder:results:mesh", self.id),
                    label: format!("{prefix}_Results_Mesh"),
                    icon: "mesh-gmsh",
                    depth: depth + 2,
                    count: None,
                    kind: ProjectNodeKind::SimItem {
                        doc_id: doc_id.to_string(),
                        study_id: self.id.clone(),
                        folder_key: "results".to_string(),
                        item_name: "__result_mesh__".to_string(),
                        badge: None,
                    },
                    children: Vec::new(),
                }];
                ccx_children.extend(field_items);

                let items = vec![
                    ProjectTreeNode {
                        key: format!("proj:doc:{doc_id}:study:{}:folder:results:pipeline", self.id),
                        label: format!("Pipeline_{prefix}_Results"),
                        icon: "post-pipeline-from-result",
                        depth: depth + 1,
                        count: None,
                        kind: ProjectNodeKind::SimItem {
                            doc_id: doc_id.to_string(),
                            study_id: self.id.clone(),
                            folder_key: "results".to_string(),
                            item_name: "__pipeline__".to_string(),
                            badge: dirty_badge.clone(),
                        },
                        children: vec![ProjectTreeNode {
                            key: format!("proj:doc:{doc_id}:study:{}:folder:results:warp", self.id),
                            label: "WarpVector".to_string(),
                            icon: "warp-filter",
                            depth: depth + 2,
                            count: None,
                            kind: ProjectNodeKind::SimItem {
                                doc_id: doc_id.to_string(),
                                study_id: self.id.clone(),
                                folder_key: "results".to_string(),
                                item_name: "__warp__".to_string(),
                                badge: None,
                            },
                            children: Vec::new(),
                        }],
                    },
                    ProjectTreeNode {
                        key: format!("proj:doc:{doc_id}:study:{}:folder:results:ccx_results", self.id),
                        label: format!("{prefix}_Results"),
                        icon: "show-result",
                        depth: depth + 1,
                        count: Some(res.fields.len()),
                        kind: ProjectNodeKind::SimItem {
                            doc_id: doc_id.to_string(),
                            study_id: self.id.clone(),
                            folder_key: "results".to_string(),
                            item_name: "__show_result__".to_string(),
                            badge: dirty_badge.clone(),
                        },
                        children: ccx_children,
                    },
                    ProjectTreeNode {
                        key: format!("proj:doc:{doc_id}:study:{}:folder:results:dat_file", self.id),
                        label: format!("{}_dat_file", prefix.to_ascii_lowercase()),
                        icon: "display-mesh-info",
                        depth: depth + 1,
                        count: None,
                        kind: ProjectNodeKind::SimItem {
                            doc_id: doc_id.to_string(),
                            study_id: self.id.clone(),
                            folder_key: "results".to_string(),
                            item_name: "__dat_file__".to_string(),
                            badge: None,
                        },
                        children: Vec::new(),
                    },
                ];
                let badge = if res.is_dirty { Some("Out of Date".into()) } else { Some("Solved".into()) };
                (items, badge, false, res.is_dirty)
            }
            None => (Vec::new(), Some("Locked".into()), true, false),
        };

        let constraint_children = self
            .constraints
            .iter()
            .enumerate()
            .map(|(i, bc)| {
                let mut node = make_item("constraints", i, bc.name.clone(), "fixed-bc", None);
                if let ProjectNodeKind::SimItem { item_name, .. } = &mut node.kind {
                    *item_name = bc.id.clone();
                }
                node
            })
            .collect::<Vec<_>>();

        let load_children = self
            .loads
            .iter()
            .enumerate()
            .map(|(i, load)| {
                let label = format!("{} ({:.1} {})", load.name, load.magnitude, load.unit);
                let mut node = make_item("loads", i, label, "force-load", None);
                if let ProjectNodeKind::SimItem { item_name, .. } = &mut node.kind {
                    *item_name = load.id.clone();
                }
                node
            })
            .collect::<Vec<_>>();

        let step_label = self.steps.first().map(|s| s.name.as_str()).unwrap_or("Solver");

        match self.workspace {
            SimWorkspace::StructuralFEM => {
                let mut nodes = vec![
                    make_folder("geometry", "Geometry", "folder", (!geom_children.is_empty()).then_some(geom_children.len()), geom_children, None, false, false),
                    make_folder("materials", "Materials", "folder", (!mat_children.is_empty()).then_some(mat_children.len()), mat_children, None, false, false),
                ];
                if !self.sections.is_empty() {
                    let sec_children = self
                        .sections
                        .iter()
                        .enumerate()
                        .map(|(i, s)| make_item("sections", i, s.name.clone(), "folder", None))
                        .collect::<Vec<_>>();
                    nodes.push(make_folder("sections", "Sections / Shells", "folder", Some(sec_children.len()), sec_children, None, false, false));
                }
                nodes.push(make_folder("mesh", "Mesh", "folder", None, Vec::new(), mesh_badge, false, mesh_dirty));
                nodes.push(make_folder("constraints", "Constraints", "folder", (!constraint_children.is_empty()).then_some(constraint_children.len()), constraint_children, None, false, false));
                nodes.push(make_folder("loads", "Loads", "folder", (!load_children.is_empty()).then_some(load_children.len()), load_children, None, false, false));
                if self.cad_links.len() > 1 || !self.contacts.is_empty() {
                    let contact_children = self
                        .contacts
                        .iter()
                        .enumerate()
                        .map(|(i, c)| make_item("contacts", i, c.name.clone(), "contact-constraint", None))
                        .collect::<Vec<_>>();
                    nodes.push(make_folder("contacts", "Contacts", "folder", (!contact_children.is_empty()).then_some(contact_children.len()), contact_children, None, false, false));
                }
                nodes.push(make_folder("steps", step_label, "folder", None, Vec::new(), None, false, false));
                nodes.push(make_folder("results", "Results", "folder", (!results_children.is_empty()).then_some(results_children.len()), results_children, results_badge, results_locked, results_dirty));
                nodes
            }
            SimWorkspace::CFD => vec![
                make_folder("fluid_domain", "Fluid Domain", "folder", (!geom_children.is_empty()).then_some(geom_children.len()), geom_children, None, false, false),
                make_folder("materials", "Fluid Properties", "folder", (!mat_children.is_empty()).then_some(mat_children.len()), mat_children, None, false, false),
                make_folder("mesh", "Mesh", "folder", None, Vec::new(), mesh_badge, false, mesh_dirty),
                make_folder("constraints", "Flow BCs", "folder", (!constraint_children.is_empty()).then_some(constraint_children.len()), constraint_children, None, false, false),
                make_folder("steps", "Solver", "folder", None, Vec::new(), None, false, false),
                make_folder("results", "Results", "folder", (!results_children.is_empty()).then_some(results_children.len()), results_children, results_badge, results_locked, results_dirty),
            ],
            SimWorkspace::Thermal => vec![
                make_folder("geometry", "Geometry", "folder", (!geom_children.is_empty()).then_some(geom_children.len()), geom_children, None, false, false),
                make_folder("materials", "Thermal Materials", "folder", (!mat_children.is_empty()).then_some(mat_children.len()), mat_children, None, false, false),
                make_folder("mesh", "Mesh", "folder", None, Vec::new(), mesh_badge, false, mesh_dirty),
                make_folder("constraints", "Thermal BCs", "folder", (!constraint_children.is_empty()).then_some(constraint_children.len()), constraint_children, None, false, false),
                make_folder("steps", "Solver", "folder", None, Vec::new(), None, false, false),
                make_folder("results", "Results", "folder", (!results_children.is_empty()).then_some(results_children.len()), results_children, results_badge, results_locked, results_dirty),
            ],
            SimWorkspace::Electromagnetic => vec![
                make_folder("geometry", "Geometry", "folder", (!geom_children.is_empty()).then_some(geom_children.len()), geom_children, None, false, false),
                make_folder("materials", "Constants / Materials", "folder", (!mat_children.is_empty()).then_some(mat_children.len()), mat_children, None, false, false),
                make_folder("mesh", "Mesh", "folder", None, Vec::new(), mesh_badge, false, mesh_dirty),
                make_folder("constraints", "EM BCs", "folder", (!constraint_children.is_empty()).then_some(constraint_children.len()), constraint_children, None, false, false),
                make_folder("steps", "Solver", "folder", None, Vec::new(), None, false, false),
                make_folder("results", "Results", "folder", (!results_children.is_empty()).then_some(results_children.len()), results_children, results_badge, results_locked, results_dirty),
            ],
            SimWorkspace::Multiphysics => vec![
                make_folder("geometry", "Geometry", "folder", (!geom_children.is_empty()).then_some(geom_children.len()), geom_children, None, false, false),
                make_folder("equations", "Equations", "folder", None, Vec::new(), None, false, false),
                make_folder("steps", "Solvers", "folder", None, Vec::new(), None, false, false),
                make_folder("mesh", "Mesh", "folder", None, Vec::new(), mesh_badge, false, mesh_dirty),
                make_folder("results", "Results", "folder", (!results_children.is_empty()).then_some(results_children.len()), results_children, results_badge, results_locked, results_dirty),
            ],
            SimWorkspace::PostProcessing => vec![
                make_folder("results", "Results", "folder", (!results_children.is_empty()).then_some(results_children.len()), results_children, results_badge, results_locked, results_dirty),
            ],
        }
    }
}
