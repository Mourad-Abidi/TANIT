//! Docked right-side Task Panels for simulation materials, meshing, and solving.
//!
//! Uses TANIT's standard [`ui_kit::Panel`] and [`ToolHost`] container docked at `Side::Right`
//! under the View Cube so every simulation option window matches, behaves, moves, and docks
//! identically to native TANIT modeling dialogs.

use tanit_theme::Tokens;

use crate::SolveApp;
use crate::sim::materials;
use crate::sim::mesher::MeshBackend;
use crate::sim::solver::SolverBackend;
use crate::tool_form::host::{SecondaryAction, ToolActions, ToolHeader, ToolHost};
use crate::ui_kit;

/// Which simulation task panel is currently docked open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimTaskPanel {
    Material,
    Mesher,
    Solver,
}

/// Selected analysis type shown in the Solver Task Panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SolverAnalysisType {
    #[default]
    Static,
    ModalFrequency,
    Thermal,
}

impl SolverAnalysisType {
    pub const ALL: [Self; 3] = [Self::Static, Self::ModalFrequency, Self::Thermal];

    fn index(self) -> usize {
        match self {
            Self::Static => 0,
            Self::ModalFrequency => 1,
            Self::Thermal => 2,
        }
    }

    fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(Self::Static)
    }
}

/// Draw the active simulation option window docked on the right side under the View Cube.
pub fn draw(app: &mut SolveApp, ctx: &egui::Context) {
    let Some(panel) = app.sim.open_panel else {
        return;
    };
    if app.dialog.is_some() {
        return;
    }

    let vp = crate::agent_chat::tool_space(app, crate::shell::content_rect(app, app.viewport.rect.unwrap_or_else(|| ctx.content_rect())));
    if !vp.is_finite() || !vp.is_positive() {
        return;
    }
    let placement = crate::shell::editor_space(app, vp);
    let side = crate::frame::Side::Right;
    let top = crate::shell::panel_top(app, placement, placement.bottom(), side);
    let docked = egui::pos2(side.anchor_x(placement), top);
    let card_key = match panel {
        SimTaskPanel::Material => "sc_sim_material_panel",
        SimTaskPanel::Mesher => "sc_sim_mesher_panel",
        SimTaskPanel::Solver => "sc_sim_solver_panel",
    };
    let drag_key = card_key;
    let moved = crate::frame::dock_offset(ctx, drag_key);
    let drag_bounds = crate::shell::tool_drag_rect(app, vp);
    let anchor = crate::frame::offset_anchor(docked, moved, drag_bounds, side);
    let frame = ui_kit::Panel::feature_frame(ctx, app.ui.layout, side);

    let (cmd_id, title) = match panel {
        SimTaskPanel::Material => ("sim.solid_material", "Solid Material"),
        SimTaskPanel::Mesher => (
            app.sim.mesher_backend.command_id(),
            match app.sim.mesher_backend {
                MeshBackend::Netgen => "Netgen Mesh Parameters",
                MeshBackend::Gmsh => "Gmsh Mesh Parameters",
                MeshBackend::Mock => "Mesh Parameters",
            },
        ),
        SimTaskPanel::Solver => (
            app.sim.solver_backend.command_id(),
            match app.sim.solver_backend {
                SolverBackend::Calculix => "CalculiX Solver",
                SolverBackend::Elmer => "Elmer Solver",
                SolverBackend::Mystran => "Mystran Solver",
                SolverBackend::Z88 => "Z88 Solver",
                SolverBackend::Mock => "Simulation Solver",
            },
        ),
    };
    let spec = tanit_engine::find_command(cmd_id);
    let icon = spec.as_ref().map_or("sim", |s| s.icon);

    let actions = match panel {
        SimTaskPanel::Material => ToolActions {
            accept: Some("OK"),
            cancel: "Cancel",
            secondary: Some(SecondaryAction::ApplyAndContinue("Apply")),
            valid: !materials::catalog().is_empty(),
            applying: false,
        },
        SimTaskPanel::Mesher => ToolActions {
            accept: Some("OK"),
            cancel: "Cancel",
            secondary: Some(SecondaryAction::ApplyAndContinue("Apply")),
            valid: true,
            applying: false,
        },
        SimTaskPanel::Solver => {
            let ready = crate::sim::overlay::active_study(app)
                .is_some_and(|s| !s.materials.is_empty() && s.mesh_data.is_some() && !s.constraints.is_empty());
            ToolActions {
                accept: Some("OK"),
                cancel: "Cancel",
                secondary: Some(SecondaryAction::ApplyAndContinue("Run")),
                valid: ready && !app.sim.job.running,
                applying: app.sim.job.running,
            }
        }
    };

    let desired_w = match panel {
        SimTaskPanel::Material => 316.0,
        SimTaskPanel::Mesher | SimTaskPanel::Solver => 278.0,
    };
    let width = crate::frame::DIALOG_MIN_W.max(desired_w).min((docked.x - drag_bounds.left()).max(crate::frame::DIALOG_MIN_W));
    let ui_panel = ui_kit::Panel::new(title, egui::Id::unique(card_key), anchor, drag_bounds, side, frame).width(width);
    let header = ToolHeader { icon, title };
    let host = ToolHost::new(ui_panel, header, actions, drag_key, moved, docked);

    let mut painted = false;
    let mut action = ui_kit::Action::None;
    let mut closed = false;
    let mut clear_mesh_clicked = false;
    let mut stop_clicked = false;

    let response = host.panel.window(ctx).show(ctx, |ui| {
        painted = ui.is_visible() && !ui.is_sizing_pass();
        let (did_close, did_action) = host.show(ui, None, |ui| {
            match panel {
                SimTaskPanel::Material => draw_material_body(app, ui),
                SimTaskPanel::Mesher => {
                    clear_mesh_clicked = draw_mesher_body(app, ui);
                }
                SimTaskPanel::Solver => {
                    stop_clicked = draw_solver_body(app, ui);
                }
            }
            ui_kit::ComputeStatus {
                text: app.sim.job.running.then(|| app.sim.job.stage.clone()),
                busy: app.sim.job.running,
                applying: app.sim.job.running,
            }
        });
        closed = did_close;
        action = did_action;
    });

    app.viewport.dialog_rect = response.filter(|_| painted).map(|r| r.response.rect);
    if let Some(r) = app.viewport.dialog_rect {
        crate::scenario::publish_rect("dialog:outer", r);
        crate::scenario::publish_target("dialog:card", r);
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.esc_handled = true;
        closed = true;
    }

    if clear_mesh_clicked {
        let _ = crate::sim::handle_command(app, "sim.clear_fem_mesh");
    }
    if stop_clicked {
        let _ = app.sim.job.cancel();
        app.set_status("Simulation stopped.", false);
    }

    if closed || action == ui_kit::Action::Cancel {
        if app.sim.job.running {
            let _ = app.sim.job.cancel();
        }
        app.sim.open_panel = None;
        app.viewport.dialog_rect = None;
        return;
    }

    if matches!(action, ui_kit::Action::Apply | ui_kit::Action::Ok) {
        let mut ok_succeeded = true;
        match panel {
            SimTaskPanel::Material => {
                if let Some(entry) = resolve_selected_material(app) {
                    crate::sim::assign_material_entry(app, entry);
                }
            }
            SimTaskPanel::Mesher => {
                let backend = match app.sim.mesher_backend {
                    MeshBackend::Mock => MeshBackend::Gmsh,
                    other => other,
                };
                app.sim.mesher_backend = backend;
                if let Err(err) = crate::sim::generate_mesh(app, backend) {
                    app.set_status(err, true);
                    ok_succeeded = false;
                }
            }
            SimTaskPanel::Solver => {
                let backend = match app.sim.solver_backend {
                    SolverBackend::Mock => SolverBackend::Calculix,
                    other => other,
                };
                app.sim.solver_backend = backend;
                if let Err(err) = crate::sim::run_solver(app, backend) {
                    app.set_status(err, true);
                    ok_succeeded = false;
                }
            }
        }
        if action == ui_kit::Action::Ok && ok_succeeded {
            app.sim.open_panel = None;
            app.viewport.dialog_rect = None;
        }
    }
}

fn resolve_selected_material(app: &SolveApp) -> Option<&'static materials::SimMaterialEntry> {
    if app.sim.material_use_cad {
        let cad_mats = crate::sim::cad_assigned_materials(app);
        if let Some((_, mat_name)) = cad_mats.get(app.sim.material_cad_selected_idx)
            && let Some(matched) = materials::match_cad_material(mat_name)
        {
            return Some(matched);
        }
    }
    materials::catalog()
        .iter()
        .find(|m| m.id == app.sim.material_selected_id)
        .or_else(|| materials::catalog().first())
}

fn draw_material_body(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let cad_mats = crate::sim::cad_assigned_materials(app);
    let has_cad = !cad_mats.is_empty();

    if has_cad {
        let mut src_idx = usize::from(!app.sim.material_use_cad);
        ui_kit::choice_row(ui, "Source", "sim_mat_source", &mut src_idx, &["CAD Model", "SIM Library (52)"]);
        app.sim.material_use_cad = src_idx == 0;
    } else {
        app.sim.material_use_cad = false;
        ui_kit::value_row(ui, "Source", "SIM Library (52)");
    }

    if app.sim.material_use_cad && has_cad {
        let labels: Vec<String> = cad_mats.iter().map(|(b, m)| format!("{b}: {m}")).collect();
        let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
        if app.sim.material_cad_selected_idx >= refs.len() {
            app.sim.material_cad_selected_idx = 0;
        }
        ui_kit::choice_row(ui, "CAD Material", "sim_mat_cad_pick", &mut app.sim.material_cad_selected_idx, &refs);
    } else {
        ui_kit::text_row(ui, "Search", &mut app.sim.material_search, "e.g. Aluminum, Steel, PEEK");

        let cats = materials::categories();
        let mut cat_labels: Vec<&str> = Vec::with_capacity(cats.len() + 1);
        cat_labels.push("All Categories");
        cat_labels.extend(cats.iter().copied());
        if app.sim.material_category_idx >= cat_labels.len() {
            app.sim.material_category_idx = 0;
        }
        ui_kit::choice_row(ui, "Category", "sim_mat_category", &mut app.sim.material_category_idx, &cat_labels);

        let selected_cat = (app.sim.material_category_idx > 0).then(|| cat_labels[app.sim.material_category_idx]);
        let query = app.sim.material_search.trim().to_ascii_lowercase();
        let filtered: Vec<&materials::SimMaterialEntry> = materials::catalog()
            .iter()
            .filter(|m| selected_cat.is_none_or(|c| m.category == c))
            .filter(|m| query.is_empty() || m.name.to_ascii_lowercase().contains(&query) || m.category.to_ascii_lowercase().contains(&query))
            .collect();

        if !filtered.is_empty() {
            let mut mat_idx = filtered.iter().position(|m| m.id == app.sim.material_selected_id).unwrap_or(0);
            let mat_names: Vec<&str> = filtered.iter().map(|m| m.name.as_str()).collect();
            ui_kit::choice_row(ui, "Material", "sim_mat_pick", &mut mat_idx, &mat_names);
            if let Some(chosen) = filtered.get(mat_idx) {
                app.sim.material_selected_id = chosen.id.clone();
            }
        } else {
            ui_kit::value_row(ui, "Material", "No matching material");
        }
    }

    if let Some(entry) = resolve_selected_material(app) {
        ui.add_space(t.space_4);
        ui_kit::text(ui, "Mechanical Properties", ui_kit::Text::Heading("sim_mat_mech"));
        ui_kit::value_row(ui, "Density", &format!("{:.1} kg/m³", entry.density_kg_m3));
        ui_kit::value_row(ui, "Young's Modulus", &format!("{:.3} GPa", entry.mechanical.youngs_modulus_gpa));
        ui_kit::value_row(ui, "Poisson Ratio", &format!("{:.3}", entry.mechanical.poissons_ratio));
        if entry.mechanical.shear_modulus_gpa > 0.0 {
            ui_kit::value_row(ui, "Shear Modulus", &format!("{:.2} GPa", entry.mechanical.shear_modulus_gpa));
        }
        if entry.mechanical.yield_strength_mpa > 0.0 {
            ui_kit::value_row(ui, "Yield Strength", &format!("{:.1} MPa", entry.mechanical.yield_strength_mpa));
        }
        if entry.mechanical.ultimate_tensile_strength_mpa > 0.0 {
            ui_kit::value_row(ui, "UTS", &format!("{:.1} MPa", entry.mechanical.ultimate_tensile_strength_mpa));
        }

        ui.add_space(t.space_4);
        ui_kit::text(ui, "Thermal Properties", ui_kit::Text::Heading("sim_mat_therm"));
        ui_kit::value_row(ui, "Conductivity", &format!("{:.3} W/m·K", entry.thermal.thermal_conductivity_w_mk));
        ui_kit::value_row(ui, "Expansion Coeff.", &format!("{:.2} µm/m·K", entry.thermal.expansion_coefficient_um_mk));
        ui_kit::value_row(ui, "Ref. Temperature", &format!("{:.2} K", entry.thermal.reference_temperature_k));
        ui_kit::value_row(ui, "Specific Heat", &format!("{:.1} J/kg·K", entry.thermal.specific_heat_capacity_j_kgk));
    }
}

fn draw_mesher_body(app: &mut SolveApp, ui: &mut egui::Ui) -> bool {
    let t = Tokens::get();
    let mut clear_clicked = false;

    let mut engine_idx = match app.sim.mesher_backend {
        MeshBackend::Netgen => 0,
        MeshBackend::Gmsh | MeshBackend::Mock => 1,
    };
    let engine_opts = ["Netgen", "Gmsh"];
    ui_kit::choice_row(ui, "Mesher", "sim_mesh_backend", &mut engine_idx, &engine_opts);
    app.sim.mesher_backend = if engine_idx == 0 { MeshBackend::Netgen } else { MeshBackend::Gmsh };

    ui_kit::row(ui, "Max Element Size", |ui| {
        ui.add(
            egui::DragValue::new(&mut app.sim.mesh_params.global_size)
                .range(0.5..=250.0)
                .speed(0.5)
                .fixed_decimals(1)
                .suffix(" mm"),
        )
    });

    let mut order_idx = if app.sim.mesh_params.element_order >= 2 { 1 } else { 0 };
    let order_opts = ["1st Order - Linear", "2nd Order - Quadratic"];
    ui_kit::choice_row(ui, "Element Order", "sim_mesh_order", &mut order_idx, &order_opts);
    app.sim.mesh_params.element_order = if order_idx == 1 { 2 } else { 1 };

    let (body_count, mesh_summary, has_mesh) = match crate::sim::overlay::active_study(app) {
        Some(study) => {
            let summary = match &study.mesh_data {
                Some(m) => format!("{} nodes · {} elems", m.node_count, m.element_count),
                None => "Not generated".to_string(),
            };
            (study.cad_links.len(), summary, study.mesh_data.is_some())
        }
        None => (0, "No active study".to_string(), false),
    };

    #[cfg(not(target_arch = "wasm32"))]
    {
        let exe_override = match app.sim.mesher_backend {
            MeshBackend::Gmsh => app.preferences.sim_gmsh_path.as_str(),
            MeshBackend::Netgen => app.preferences.sim_netgen_path.as_str(),
            MeshBackend::Mock => "",
        };
        let found = crate::sim::mesher::CliMeshEngine::find_binary_configured(
            app.sim.mesher_backend,
            &app.preferences.sim_meshers_dir,
            exe_override,
        );
        let label = match found {
            Some(p) => format!("Ready ({})", p.file_name().and_then(|n| n.to_str()).unwrap_or("binary")),
            None => "Not found (Settings → Tools)".to_string(),
        };
        ui_kit::value_row(ui, "Engine", &label);
    }

    ui_kit::value_row(ui, "Linked Bodies", &body_count.to_string());
    ui_kit::value_row(ui, "Status", &mesh_summary);

    if has_mesh {
        ui.add_space(t.space_4);
        clear_clicked = ui_kit::action_row(ui, "sim_clear_mesh", "Clear Mesh");
    }

    clear_clicked
}

fn draw_solver_body(app: &mut SolveApp, ui: &mut egui::Ui) -> bool {
    let t = Tokens::get();
    let mut stop_clicked = false;

    let mut solver_idx = match app.sim.solver_backend {
        SolverBackend::Calculix | SolverBackend::Mock => 0,
        SolverBackend::Elmer => 1,
        SolverBackend::Mystran => 2,
        SolverBackend::Z88 => 3,
    };
    let solver_opts = ["CalculiX", "Elmer", "Mystran", "Z88"];
    ui_kit::choice_row(ui, "Solver", "sim_solver_backend", &mut solver_idx, &solver_opts);
    app.sim.solver_backend = match solver_idx {
        1 => SolverBackend::Elmer,
        2 => SolverBackend::Mystran,
        3 => SolverBackend::Z88,
        _ => SolverBackend::Calculix,
    };

    #[cfg(not(target_arch = "wasm32"))]
    {
        let exe_override = match app.sim.solver_backend {
            SolverBackend::Calculix => app.preferences.sim_calculix_path.as_str(),
            SolverBackend::Elmer => app.preferences.sim_elmer_path.as_str(),
            SolverBackend::Mystran => app.preferences.sim_mystran_path.as_str(),
            SolverBackend::Z88 => app.preferences.sim_z88_path.as_str(),
            SolverBackend::Mock => "",
        };
        let found = crate::sim::solver::CliPhysicsSolver::find_binary_configured(
            app.sim.solver_backend,
            &app.preferences.sim_solvers_dir,
            exe_override,
        );
        let label = match found {
            Some(p) => format!("Ready ({})", p.file_name().and_then(|n| n.to_str()).unwrap_or("binary")),
            None => "Not found (Settings → Tools)".to_string(),
        };
        ui_kit::value_row(ui, "Engine", &label);
    }

    let mut type_idx = app.sim.analysis_type.index();
    let type_opts = ["Static", "Modal / Frequency", "Thermal"];
    ui_kit::choice_row(ui, "Analysis Type", "sim_analysis_type", &mut type_idx, &type_opts);
    app.sim.analysis_type = SolverAnalysisType::from_index(type_idx);

    if let Some(study) = crate::sim::overlay::active_study(app) {
        let mat_ok = !study.materials.is_empty();
        let mesh_ok = study.mesh_data.is_some();
        let bc_ok = !study.constraints.is_empty();
        let load_ok = !study.loads.is_empty();

        ui.add_space(t.space_4);
        ui_kit::text(ui, "Prerequisites", ui_kit::Text::Heading("sim_prereqs"));
        ui_kit::value_row(ui, "Material", if mat_ok { "Ready" } else { "Missing" });
        ui_kit::value_row(ui, "Mesh", if mesh_ok { "Ready" } else { "Not Generated" });
        ui_kit::value_row(ui, "Constraints", if bc_ok { "Ready" } else { "Missing" });
        ui_kit::value_row(ui, "Loads", if load_ok { "Ready" } else { "Optional" });
    }

    if app.sim.job.running {
        ui.add_space(t.space_4);
        ui.add(egui::ProgressBar::new(app.sim.job.progress).text(app.sim.job.stage.as_str()));
        stop_clicked = ui_kit::action_row(ui, "sim_stop_solver", "Stop");
    }

    stop_clicked
}
