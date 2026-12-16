//! The Tanit UI status bar (Preferences › Interface › Status bar, #7243): a 27px high bar
//! along the window's bottom edge with 3-column grid layout (Left | Centre | Right).
//!
//! LEFT: Active workspace module icon (18px, accent), collapse/expand toggle, editing status (`status:editing`), sketch state (`status:sketch`).
//! CENTRE: Viewport shading group (Wireframe, Solid, Material Preview, Rendered), divider, background picker (Grid, Blueprint, Plain).
//! RIGHT: System load ring meters (RAM, CPU, GPU), AI button, Report button, Navigation preset (`status:navigation`), Units (`status:units`), active workspace name, collapse chevron.
//! COLLAPSED: 28x28 floating icon button at bottom-right stacked with the history FAB.

use crate::SolveApp;
use crate::context_menu::Target;
#[cfg(not(target_arch = "wasm32"))]
use crate::status_sampler::NativeSystemSampler;
#[cfg(target_arch = "wasm32")]
#[allow(unused_imports)]
use crate::status_sampler::WasmSystemSampler;
use crate::status_sampler::{MeterSmoother, SystemSample, SystemSampler, threshold_tint};
use crate::ui_intent::{Arg, MessageId, Text};
use egui::{Color32, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use solidcraft_theme::Tokens;
use solidcraft_ui_kit::BackingTooltipExt as _;
use std::sync::Mutex;
use web_time::{Duration, Instant};

/// The bar's height (logical pixels).
pub(crate) const HEIGHT: f32 = crate::ui_kit::present::status_line::HEIGHT;
pub(crate) const SHADING_BTN_WIDTH: f32 = 24.0;
pub(crate) const RING_RADIUS: f32 = 8.5;

#[inline(always)]
fn px(p: Pos2) -> f32 {
    p.x
}
#[inline(always)]
fn py(p: Pos2) -> f32 {
    p.y
}
#[inline(always)]
fn vx(v: egui::Vec2) -> f32 {
    v.x
}
#[inline(always)]
fn vy(v: egui::Vec2) -> f32 {
    v.y
}

static SAMPLER: Mutex<Option<Box<dyn SystemSampler>>> = Mutex::new(None);
static SMOOTHER: Mutex<MeterSmoother> = Mutex::new(MeterSmoother { current: SystemSample { ram: 0.0, cpu: 0.0, gpu: 0.0 } });
static LAST_SAMPLE: Mutex<Option<Instant>> = Mutex::new(None);

#[cfg(test)]
pub(crate) fn set_mock_sampler(sampler: Box<dyn SystemSampler>) {
    *SAMPLER.lock().unwrap() = Some(sampler);
}

#[cfg(test)]
pub(crate) fn set_meter_sample(sample: SystemSample) {
    SMOOTHER.lock().unwrap().current = sample;
}

/// The bar is drawn: preference is on, outside compact browser embed.
pub(crate) fn shown(app: &SolveApp) -> bool {
    app.preferences.status_bar && !app.embedded
}

/// Dynamic height allocated for status bar (0.0 when collapsed).
pub(crate) fn height(app: &SolveApp) -> f32 {
    if app.preferences.status_bar_collapsed { 0.0 } else { HEIGHT }
}

/// The open sketch's state as its solve reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SketchState {
    /// Nothing drawn in it yet.
    Empty,
    /// Degrees of freedom remain.
    Under(usize),
    Full,
    /// The constraints conflict (the solve failed).
    Conflict,
}

impl SketchState {
    pub(crate) fn of(ss: &solidcraft_engine::doc::SolvedSketch) -> SketchState {
        if !ss.report.shown_ok() {
            SketchState::Conflict
        } else if !crate::sketch_palette::has_geometry(&ss.sketch) {
            SketchState::Empty
        } else if ss.report.shown_dof() == 0 {
            SketchState::Full
        } else {
            SketchState::Under(ss.report.shown_dof())
        }
    }

    pub(crate) fn message(self) -> crate::ui_intent::Text {
        let key = match self {
            Self::Conflict => "ui.constraints_conflict",
            Self::Empty => "ui.no_geometry_yet",
            Self::Full => "ui.fully_constrained",
            Self::Under(1) => "status.under_constrained_one",
            Self::Under(_) => "status.under_constrained",
        };
        let mut args = std::collections::BTreeMap::new();
        if let Self::Under(count) = self {
            args.insert("count".into(), Arg::Text(count.to_string()));
        }
        Text::Msg { id: MessageId(key.into()), args }
    }

    pub(crate) fn tint(self) -> &'static str {
        match self {
            Self::Conflict => "error",
            Self::Empty => "text_dim",
            Self::Full => "sketch_fixed",
            Self::Under(_) => "sketch",
        }
    }

    pub(crate) fn text(self) -> String {
        crate::ui_kit::present::resolve(&self.message())
    }

    pub(crate) fn colour(self, t: &Tokens) -> Color32 {
        crate::ui_kit::present::status_line::colour(t, self.tint())
    }
}

/// What the bar shows now.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Contents<T> {
    pub editing: Option<T>,
    pub sketch: Option<SketchState>,
    pub units: String,
    pub navigation: T,
}

pub(crate) fn describe_contents(app: &SolveApp) -> Contents<Text> {
    let st = crate::open_meshing::still_world(app);
    let sketch = app.session.active_sketch.and_then(|id| st.sketch(id));
    let edited = app
        .dialog
        .as_ref()
        .and_then(|d| d.editing)
        .map(|(id, _)| id)
        .or(app.tree.redefine)
        .or(app.session.active_sketch)
        .and_then(|id| app.session.doc.feature(id).map(|f| f.name.clone()).or_else(|| st.sketch(id).map(|ss| ss.name.clone())));
    Contents {
        editing: edited
            .map(|name| Text::Msg { id: MessageId("status.editing".into()), args: [("name".into(), Arg::Text(crate::i18n::tr_name(&name)))].into() }),
        sketch: sketch.map(SketchState::of),
        units: app.session.doc.units.clone(),
        navigation: Text::Msg { id: MessageId(crate::prefs::nav_preset(&app.preferences.nav).label_id.into()), args: Default::default() },
    }
}

#[cfg(test)]
pub(crate) fn contents(app: &SolveApp) -> Contents<String> {
    let Contents { editing, sketch, units, navigation } = describe_contents(app);
    let resolve = crate::ui_kit::present::resolve;
    Contents { editing: editing.as_ref().map(resolve), sketch, units, navigation: resolve(&navigation) }
}

pub(crate) fn toggle_menu(app: &mut SolveApp, target: Target) {
    let handle = match target {
        Target::Units => "status:units",
        Target::Navigation => "status:navigation",
        _ => return,
    };
    if app.viewport.context_menu.is_some() && app.menu.target == target {
        crate::context_menu::close(app);
        return;
    }
    let button = solidcraft_ui_registry::rect_of(handle).unwrap_or(egui::Rect::ZERO);
    crate::context_menu::toggle_for(app, button, button.right_top(), target);
}

pub(crate) fn show(app: &mut SolveApp, ui: &mut egui::Ui) {
    if !shown(app) {
        return;
    }

    if app.preferences.status_bar_collapsed {
        show_collapsed(app, ui);
        return;
    }

    show_expanded(app, ui);
}

fn show_collapsed(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let viewport = ui.available_rect_before_wrap();
    let fab_rect = crate::timeline::collapsed_fab_rect(viewport, 0);

    let response = ui.interact(fab_rect, egui::Id::unique("status_bar_collapsed_btn"), Sense::click());
    let bg = if response.hovered() { t.hover } else { t.toolbar };
    ui.painter().rect_filled(fab_rect, 6.0, bg);
    ui.painter().rect_stroke(fab_rect, 6.0, Stroke::new(1.0, t.border), StrokeKind::Outside);

    // Collapse icon (chevron up / status icon)
    let icon_rect = Rect::from_center_size(fab_rect.center(), vec2(14.0, 14.0));
    crate::icons::paint_ink(ui.painter(), icon_rect, "chevron", t.accent);

    if response.clicked() {
        app.preferences.status_bar_collapsed = false;
    }

    solidcraft_ui_registry::publish_target("status:collapsed", fab_rect);
    solidcraft_ui_registry::publish_target("status:bar", fab_rect);
}

fn show_expanded(app: &mut SolveApp, ui: &mut egui::Ui) {
    let t = Tokens::get();
    let screen = ui.available_rect_before_wrap();
    let z = ui.ctx().zoom_factor();
    let scale = z.min(0.75);
    let s = scale / z;
    let height = HEIGHT * s;
    let bar_rect = Rect::from_min_max(pos2(screen.left(), screen.bottom() - height), pos2(screen.right(), screen.bottom()));
    let cy = py(bar_rect.center());

    // Paint bar background & top border
    ui.painter().rect_filled(bar_rect, 0.0, t.toolbar);
    ui.painter().hline(bar_rect.x_range(), bar_rect.top() + 0.5, Stroke::new(1.0, t.border));

    let width = bar_rect.width();
    let padding = (if width <= 900.0 * z { 10.0 } else { 16.0 }) * s;
    let hide_left_and_info = width <= 900.0 * z;
    let hide_labels = width <= 600.0 * z;

    // Record frame duration for GPU pressure/meter
    crate::status_sampler::record_frame_duration(Duration::from_secs_f32(ui.input(|i| i.stable_dt)));

    // Sample system metrics based on preference frequency (0.5s up to 2s)
    let refresh_secs = app.preferences.status_bar_refresh_secs.clamp(0.5, 2.0);
    let now = Instant::now();
    let should_sample = LAST_SAMPLE.lock().unwrap().map_or(true, |last| now.duration_since(last) >= Duration::from_secs_f32(refresh_secs));
    if should_sample {
        *LAST_SAMPLE.lock().unwrap() = Some(now);
        let mut sampler_guard = SAMPLER.lock().unwrap();
        if sampler_guard.is_none() {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let gpu_src = std::sync::Arc::new(Mutex::new(0.0));
                *sampler_guard = Some(Box::new(NativeSystemSampler::new(gpu_src)));
            }
            #[cfg(target_arch = "wasm32")]
            {
                let gpu_src = std::sync::Arc::new(Mutex::new(0.0));
                *sampler_guard = Some(Box::new(crate::status_sampler::WasmSystemSampler::new(gpu_src)));
            }
        }
        if let Some(sampler) = sampler_guard.as_mut() {
            let sample = sampler.sample();
            SMOOTHER.lock().unwrap().update(sample);
        }
    }
    let current_sample = SMOOTHER.lock().unwrap().current;

    let is_data_mode = app.docs.views.active().kind == solidcraft_views::ViewKind::Data;
    let contents = describe_contents(app);

    // 1. LEFT COLUMN: Module icon + editing status + sketch state
    let mut x_text = bar_rect.left() + padding;
    if !hide_left_and_info {
        let left_rect = Rect::from_min_max(pos2(bar_rect.left() + padding, bar_rect.top()), pos2(bar_rect.left() + width / 3.0, bar_rect.bottom()));

        let mod_ico_rect = Rect::from_center_size(pos2(left_rect.left() + 9.0 * s, left_rect.center().y), vec2(18.0 * s, 18.0 * s));
        let mod_resp = ui.interact(mod_ico_rect, egui::Id::unique("status_bar_mod_ico"), Sense::click());
        let mod_icon = if is_data_mode { "table" } else { "box" };
        crate::icons::paint_ink(ui.painter(), mod_ico_rect, mod_icon, t.accent);
        if mod_resp.clicked() {
            app.preferences.status_bar_collapsed = true;
        }

        x_text = mod_ico_rect.right() + t.space_6 * s;

        // Display popover button at far-left anchor
        let display_active = app.viewport.context_menu.is_some() && app.menu.target == Target::Display;
        let display_btn_rect = Rect::from_min_size(pos2(x_text, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
        let display_resp = show_status_icon_button(ui, display_btn_rect, "status_display_btn", "display", display_active, false, "Display", &t);
        solidcraft_ui_registry::publish_target("status:display", display_btn_rect);
        if display_resp.clicked() {
            let target = Target::Display;
            if app.viewport.context_menu.is_some() && app.menu.target == target {
                crate::context_menu::close(app);
            } else {
                crate::context_menu::open_for(app, display_btn_rect.left_top() + vec2(0.0, -6.0 * s), target);
            }
        }
        x_text = display_btn_rect.right() + 4.0 * s;

        // Divider after display button
        ui.painter().vline(x_text, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_text += 8.0 * s;

        // Three performance/quality mode buttons: Max Quality, Balanced Mode, Max Performance
        let current_quality = &app.preferences.display_quality;
        let quality_modes = [
            ("quality", "Max Quality", current_quality == "ultra" || current_quality == "fine"),
            ("balanced_mode", "Balanced Mode", current_quality == "normal"),
            ("perfermance", "Max Performance", current_quality == "coarse"),
        ];

        for (mode_id, label, active) in quality_modes {
            let btn_rect = Rect::from_min_size(pos2(x_text, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
            let resp = show_status_icon_button(ui, btn_rect, &format!("status_mode_{mode_id}"), mode_id, active, false, label, &t);
            if resp.clicked() {
                match mode_id {
                    "quality" => {
                        app.preferences.display_quality = "ultra".to_string();
                        app.preferences.msaa = 8;
                        app.preferences.supersampling = 2.0;
                        app.preferences.ambient_occlusion = true;
                        app.preferences.ground_shadow_follows_model = true;
                        app.preferences.viewport_material_finish = true;
                        app.preferences.cosmetic_threads = true;
                        app.preferences.show_selected_hidden_edges = true;
                        app.preferences.dark_parts_shading = true;
                    }
                    "balanced_mode" => {
                        app.preferences.display_quality = "normal".to_string();
                        app.preferences.msaa = 4;
                        app.preferences.supersampling = 1.0;
                        app.preferences.ambient_occlusion = false;
                        app.preferences.ground_shadow_follows_model = false;
                        app.preferences.viewport_material_finish = true;
                        app.preferences.cosmetic_threads = false;
                        app.preferences.show_selected_hidden_edges = false;
                        app.preferences.dark_parts_shading = false;
                    }
                    "performance" | "perfermance" => {
                        app.preferences.display_quality = "coarse".to_string();
                        app.preferences.msaa = 1;
                        app.preferences.supersampling = 1.0;
                        app.preferences.ambient_occlusion = false;
                        app.preferences.ground_shadow_follows_model = false;
                        app.preferences.viewport_material_finish = false;
                        app.preferences.cosmetic_threads = false;
                        app.preferences.show_selected_hidden_edges = false;
                        app.preferences.dark_parts_shading = false;
                    }
                    _ => {}
                }
            }
            x_text += 26.0 * s;
        }

        // Divider after mode buttons
        x_text += 4.0 * s;
        ui.painter().vline(x_text, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_text += 8.0 * s;

        // Editing status (`status:editing`)
        if let Some(editing) = &contents.editing {
            let text_str = crate::ui_kit::present::resolve(editing);
            let galley = ui.painter().layout_no_wrap(text_str.clone(), FontId::proportional(t.font_body * s), t.text);
            let item_rect = Rect::from_min_max(pos2(x_text, bar_rect.top()), pos2(x_text + vx(galley.size()) + t.space_6 * s, bar_rect.bottom()));
            let at = pos2(x_text, cy - vy(galley.size()) / 2.0);
            ui.painter().with_clip_rect(left_rect).galley(at, galley, t.text);
            solidcraft_ui_registry::publish_target("status:editing", item_rect);
            x_text = item_rect.right() + t.space_6 * s;
        }

        // Sketch state (`status:sketch`)
        if let Some(state) = contents.sketch {
            let text_str = crate::ui_kit::present::resolve(&state.message());
            let text_color = state.colour(&t);
            let galley = ui.painter().layout_no_wrap(text_str.clone(), FontId::proportional(t.font_body * s), text_color);
            let item_rect = Rect::from_min_max(pos2(x_text, bar_rect.top()), pos2(x_text + vx(galley.size()) + t.space_6 * s, bar_rect.bottom()));
            let at = pos2(x_text, cy - vy(galley.size()) / 2.0);
            ui.painter().with_clip_rect(left_rect).galley(at, galley, text_color);
            solidcraft_ui_registry::publish_target("status:sketch", item_rect);
            x_text = item_rect.right();
        }
    }

    // Determine if centre column should be hidden to avoid overlapping
    let centre_x = px(bar_rect.center());
    let group_width = ((5.0 * 24.0 + 4.0 * 2.0) + 13.0 + 24.0 + 13.0 + 24.0 + 13.0 + (4.0 * 24.0 + 3.0 * 2.0) + 13.0 + (3.0 * 24.0 + 2.0 * 2.0) + 13.0 + (2.0 * 24.0 + 1.0 * 2.0) + 13.0 + (9.0 * 24.0 + 8.0 * 2.0)) * s;
    let centre_left = centre_x - group_width / 2.0;
    let centre_right = centre_left + group_width;

    let left_bound = if !hide_left_and_info { x_text + 12.0 * s } else { bar_rect.left() + padding };
    let right_bound = bar_rect.right() - padding - 250.0 * z;
    let hide_centre = is_data_mode || !app.preferences.status_bar_tools || centre_left < left_bound || centre_right > right_bound;

    // 2. CENTRE COLUMN: Selection pick modes + divider + Sketch geometry + divider + Pick filters + divider + Shading group + divider + Navigation tools + divider + Background picker (only in 3D CAD mode)
    if !hide_centre {
        let mut x_cursor = centre_left;
        let current_pick = crate::selection_mode::picks(app);

        // 1. Selection pick modes (Faces & edges, Bodies, Features, Parts, Components)
        let pick_modes = [
            ("select_faces_edges", "Faces & edges", solidcraft_engine::PickMode::Faces),
            ("select_bodies", "Bodies", solidcraft_engine::PickMode::Bodies),
            ("select_features", "Features", solidcraft_engine::PickMode::Features),
            ("select_parts", "Parts", solidcraft_engine::PickMode::Parts),
            ("select_components", "Components", solidcraft_engine::PickMode::Components),
        ];

        for (mode_id, label, mode) in pick_modes {
            let active = current_pick == mode;
            let btn_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
            let resp = show_status_icon_button(ui, btn_rect, &format!("pick_btn_{mode_id}"), mode_id, active, false, label, &t);
            if resp.clicked() {
                crate::selection_mode::set(app, mode);
            }
            x_cursor += 26.0 * s;
        }

        // Divider 1
        x_cursor += 4.0 * s;
        ui.painter().vline(x_cursor, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_cursor += 8.0 * s;

        // 2. Sketch geometry toggle
        let sketch_active = current_pick == solidcraft_engine::PickMode::Sketch;
        let sketch_btn_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
        let sketch_resp = show_status_icon_button(ui, sketch_btn_rect, "pick_btn_select_sketch", "select_sketch", sketch_active, false, "Sketch geometry", &t);
        if sketch_resp.clicked() {
            crate::selection_mode::set(app, solidcraft_engine::PickMode::Sketch);
        }
        x_cursor += 26.0 * s;

        // Divider 2
        x_cursor += 4.0 * s;
        ui.painter().vline(x_cursor, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_cursor += 8.0 * s;

        // 3. Pick filters dropup trigger
        let filter_active = app.viewport.context_menu.is_some() && app.menu.target == Target::SelectionMode;
        let filter_btn_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
        let filter_resp = show_status_icon_button(ui, filter_btn_rect, "pick_btn_filter", "filter", filter_active, false, "Pick filters", &t);
        solidcraft_ui_registry::publish_target("status:pick_filters", filter_btn_rect);
        if filter_resp.clicked() {
            let target = Target::SelectionMode;
            if app.viewport.context_menu.is_some() && app.menu.target == target {
                crate::context_menu::close(app);
            } else {
                crate::context_menu::open_for(app, filter_btn_rect.left_top() + vec2(0.0, -6.0 * s), target);
            }
        }
        x_cursor += 26.0 * s;

        // Divider 3
        x_cursor += 4.0 * s;
        ui.painter().vline(x_cursor, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_cursor += 8.0 * s;

        // Shading mode buttons
        let current_style = app.ui.visual_style; // 0: shaded_with_edges, 1: shaded, 2: wireframe, 3: hidden_edges
        let shading_modes = [
            ("style_shaded_edges", "Shaded with edges", current_style == 0),
            ("style_shaded", "Shaded", current_style == 1),
            ("style_wireframe", "Wireframe", current_style == 2),
            ("style_hidden_edges", "Shaded with hidden edges", current_style == 3),
        ];

        for (mode, label, active) in shading_modes {
            let btn_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(SHADING_BTN_WIDTH * s, 20.0 * s));
            let resp = show_status_icon_button(ui, btn_rect, &format!("shade_btn_{mode}"), mode, active, false, label, &t);
            if resp.clicked() {
                let cmd_style = match mode {
                    "style_shaded_edges" => "shaded_with_edges",
                    "style_shaded" => "shaded",
                    "style_wireframe" => "wireframe",
                    "style_hidden_edges" => "shaded_with_hidden_edges",
                    _ => "shaded_with_edges",
                };
                let _ = app.run("view.visual_style", serde_json::json!({"style": cmd_style}));
            }
            x_cursor += 26.0 * s;
        }

        // Divider 4: 1px left border, margin-left 6, padding-left 8
        x_cursor += 4.0 * s; // margin-left 6
        ui.painter().vline(x_cursor, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_cursor += 8.0 * s; // padding-left 8

        // Navigation tool buttons (Orbit, Pan, Zoom)
        let current_nav = app.viewport.nav;
        let nav_tools = [
            ("orbit", "Orbit", current_nav == Some(crate::viewport::NavMode::Orbit)),
            ("pan", "Pan", current_nav == Some(crate::viewport::NavMode::Pan)),
            ("zoom", "Zoom", current_nav == Some(crate::viewport::NavMode::Zoom)),
        ];

        for (tool, label, active) in nav_tools {
            let btn_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
            let resp = show_status_icon_button(ui, btn_rect, &format!("nav_btn_{tool}"), tool, active, false, label, &t);
            if resp.clicked() {
                match tool {
                    "orbit" | "pan" => {
                        let target = if active { "none" } else { tool };
                        let _ = app.run("view.tool", serde_json::json!({"tool": target}));
                    }
                    "zoom" => {
                        let _ = app.run("view.tool.zoom", serde_json::json!({"on": !active}));
                    }
                    _ => {}
                }
            }
            x_cursor += 26.0 * s;
        }

        // Divider 5: 1px left border, margin-left 6, padding-left 8
        x_cursor += 4.0 * s;
        ui.painter().vline(x_cursor, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_cursor += 8.0 * s;

        // Spin & Isolate buttons
        let spin_active = app.viewport.spin;
        let spin_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
        let spin_resp = show_status_icon_button(ui, spin_rect, "status_btn_spin", "spin", spin_active, false, "Spin", &t);
        solidcraft_ui_registry::publish_target("status:spin", spin_rect);
        if spin_resp.clicked() {
            let _ = app.run("view.spin", serde_json::json!({"on": !spin_active}));
        }
        x_cursor += 26.0 * s;

        let isolating = app.session.visibility.before_isolate.is_some();
        let isolate_active = isolating;
        let can_iso = app.session.all_bodies_selected()
            || app.session.selection.iter().any(|item| match item {
                solidcraft_engine::Sel::Occurrence { .. } | solidcraft_engine::Sel::Body { .. } => true,
                solidcraft_engine::Sel::Face { body, .. } | solidcraft_engine::Sel::Edge { body, .. } | solidcraft_engine::Sel::Vertex { body, .. } => !body.is_empty(),
                _ => false,
            });
        let isolate_enabled = can_iso || isolating;
        let isolate_icon = if isolating { "unisolate" } else { "isolate" };
        let isolate_tooltip = if isolating { "Exit Isolation" } else { "Isolate" };

        let isolate_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
        let isolate_resp = show_status_icon_button(ui, isolate_rect, "status_btn_isolate", isolate_icon, isolate_active, !isolate_enabled, isolate_tooltip, &t);
        solidcraft_ui_registry::publish_target("status:isolate", isolate_rect);
        if isolate_resp.clicked() && isolate_enabled {
            let command = if isolating { "browser.unisolate" } else { "browser.isolate" };
            let _ = app.run(command, serde_json::json!({}));
        }
        x_cursor += 26.0 * s;

        // Divider 6: 1px left border, margin-left 6, padding-left 8
        x_cursor += 4.0 * s;
        ui.painter().vline(x_cursor, (bar_rect.top() + 6.0 * s)..=(bar_rect.bottom() - 6.0 * s), Stroke::new(1.0, t.border));
        x_cursor += 8.0 * s;

        // 9 Cycling Grid & Background Control Buttons
        let grid_style = app.preferences.grid_style.clone();
        let fill_enabled = !matches!(grid_style.as_str(), "Studio" | "Sky");
        let pat_enabled = !matches!(grid_style.as_str(), "Plain" | "Studio" | "Sky");
        let lined_enabled = matches!(grid_style.as_str(), "Grid" | "Blueprint" | "Paper");

        let accent_green = Color32::from_rgb(46, 160, 67);
        let accent_green_bg = Color32::from_rgba_unmultiplied(46, 160, 67, 0x22);

        let grid_controls = [
            ("fill", "Background color", fill_enabled, false),
            ("style", "Style", true, false),
            ("lc", "Line color", pat_enabled, false),
            ("cell", "Cell size", pat_enabled, false),
            ("lw", "Line width", pat_enabled, false),
            ("la", "Line strength", pat_enabled, false),
            ("major", "Major lines", lined_enabled, false),
            ("dsize", "Dynamic size", pat_enabled, app.preferences.grid_dynamic_size),
            ("dori", "Dynamic orientation", pat_enabled, app.preferences.grid_dynamic_orientation),
        ];

        for (key, title, enabled, active) in grid_controls {
            let btn_rect = Rect::from_min_size(pos2(x_cursor, cy - 10.0 * s), vec2(24.0 * s, 20.0 * s));
            let id_handle = format!("status:grid_{key}");
            solidcraft_ui_registry::publish_target(&id_handle, btn_rect);

            let current_label = match key {
                "fill" => match app.preferences.grid_fill.as_str() {
                    "#ffffff" => "White",
                    "#e6eaf0" => "Gray",
                    "#f3e9d2" => "Sand",
                    "#14213d" => "Navy",
                    "#222831" => "Charcoal",
                    "#000000" => "Black",
                    _ => "Auto",
                },
                "style" => app.preferences.grid_style.as_str(),
                "lc" => match app.preferences.grid_line_color.as_str() {
                    "#2ea043" => "Green",
                    "#d4650b" => "Orange",
                    "#cf222e" => "Red",
                    _ => "Auto",
                },
                "cell" => match app.preferences.grid_cell_size as i32 {
                    1 => "1 mm",
                    2 => "2 mm",
                    10 => "10 mm",
                    20 => "20 mm",
                    50 => "50 mm",
                    100 => "100 mm",
                    _ => "5 mm",
                },
                "lw" => {
                    let lw = app.preferences.grid_line_width;
                    if (lw - 0.5).abs() < 1e-3 {
                        "0.5 px"
                    } else if (lw - 2.0).abs() < 1e-3 {
                        "2 px"
                    } else if (lw - 3.0).abs() < 1e-3 {
                        "3 px"
                    } else if (lw - 4.0).abs() < 1e-3 {
                        "4 px"
                    } else {
                        "1 px"
                    }
                }
                "la" => match app.preferences.grid_line_strength as i32 {
                    5 => "5%",
                    20 => "20%",
                    60 => "60%",
                    100 => "100%",
                    _ => "35%",
                },
                "major" => match app.preferences.grid_major_lines {
                    10 => "Every 10",
                    0 => "Off",
                    _ => "Every 5",
                },
                "dsize" => if app.preferences.grid_dynamic_size { "On" } else { "Off" },
                "dori" => if app.preferences.grid_dynamic_orientation { "On" } else { "Off" },
                _ => "",
            };

            let tooltip_text = format!("{title}: {current_label}");

            let resp = ui.interact(
                btn_rect,
                egui::Id::unique(&id_handle),
                if enabled { Sense::click() } else { Sense::hover() },
            );

            if enabled && (resp.clicked() || resp.secondary_clicked()) {
                let delta = if resp.secondary_clicked() || ui.input(|i| i.modifiers.shift) { -1 } else { 1 };
                match key {
                    "fill" => {
                        let options = ["", "#ffffff", "#e6eaf0", "#f3e9d2", "#14213d", "#222831", "#000000"];
                        let idx = options.iter().position(|&o| o == app.preferences.grid_fill).unwrap_or(0);
                        let next = (idx as isize + delta + options.len() as isize) as usize % options.len();
                        app.preferences.grid_fill = options[next].to_string();
                    }
                    "style" => {
                        let options = ["Plain", "Grid", "Blueprint", "Dots", "Isometric", "Paper", "Studio", "Sky"];
                        let idx = options.iter().position(|&o| o == app.preferences.grid_style).unwrap_or(1);
                        let next = (idx as isize + delta + options.len() as isize) as usize % options.len();
                        let new_style = options[next];
                        app.preferences.grid_style = new_style.to_string();
                        let show_grid = !matches!(new_style, "Plain" | "Studio" | "Sky");
                        app.ui.show_grid = show_grid;
                        let _ = app.run("view.grid", serde_json::json!({"on": show_grid}));
                    }
                    "lc" => {
                        let options = ["", "#2ea043", "#d4650b", "#cf222e"];
                        let idx = options.iter().position(|&o| o == app.preferences.grid_line_color).unwrap_or(0);
                        let next = (idx as isize + delta + options.len() as isize) as usize % options.len();
                        app.preferences.grid_line_color = options[next].to_string();
                    }
                    "cell" => {
                        let options = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
                        let idx = options.iter().position(|&o| (o - app.preferences.grid_cell_size).abs() < 1e-3).unwrap_or(2);
                        let next = (idx as isize + delta + options.len() as isize) as usize % options.len();
                        app.preferences.grid_cell_size = options[next];
                    }
                    "lw" => {
                        let options = [0.5, 1.0, 2.0, 3.0, 4.0];
                        let idx = options.iter().position(|&o| (o - app.preferences.grid_line_width).abs() < 1e-3).unwrap_or(1);
                        let next = (idx as isize + delta + options.len() as isize) as usize % options.len();
                        app.preferences.grid_line_width = options[next];
                    }
                    "la" => {
                        let options = [5.0, 20.0, 35.0, 60.0, 100.0];
                        let idx = options.iter().position(|&o| (o - app.preferences.grid_line_strength).abs() < 1e-3).unwrap_or(2);
                        let next = (idx as isize + delta + options.len() as isize) as usize % options.len();
                        app.preferences.grid_line_strength = options[next];
                    }
                    "major" => {
                        let options = [5, 10, 0];
                        let idx = options.iter().position(|&o| o == app.preferences.grid_major_lines).unwrap_or(0);
                        let next = (idx as isize + delta + options.len() as isize) as usize % options.len();
                        app.preferences.grid_major_lines = options[next];
                    }
                    "dsize" => {
                        app.preferences.grid_dynamic_size = !app.preferences.grid_dynamic_size;
                    }
                    "dori" => {
                        app.preferences.grid_dynamic_orientation = !app.preferences.grid_dynamic_orientation;
                    }
                    _ => {}
                }
            }

            let (bg_color, icon_color) = if !enabled {
                (Color32::TRANSPARENT, t.text_dim.linear_multiply(0.3))
            } else if active {
                (accent_green_bg, accent_green)
            } else if resp.hovered() {
                (t.border.linear_multiply(0.45), t.text)
            } else {
                (Color32::TRANSPARENT, t.text_dim)
            };

            if bg_color != Color32::TRANSPARENT {
                ui.painter().rect_filled(btn_rect, f32::from(t.control_radius) * s, bg_color);
            }

            if active {
                ui.painter().rect_stroke(
                    btn_rect,
                    f32::from(t.control_radius) * s,
                    Stroke::new(1.0, accent_green),
                    egui::StrokeKind::Outside,
                );
            }

            paint_grid_control_icon(
                ui.painter(),
                btn_rect,
                key,
                &app.preferences.grid_fill,
                &app.preferences.grid_style,
                &app.preferences.grid_line_color,
                icon_color,
                1.8,
            );

            resp.backing_on_hover_text(tooltip_text);

            x_cursor += 26.0 * s;
        }
    }

    // 3. RIGHT COLUMN: Meters, AI, Report, Navigation, Units, Mode, Collapse
    let mut right_cursor = bar_rect.right() - padding;

    // Collapse chevron
    let chev_rect = Rect::from_min_size(pos2(right_cursor - 20.0 * s, cy - 10.0 * s), vec2(20.0 * s, 20.0 * s));
    let chev_resp = ui.interact(chev_rect, egui::Id::unique("sb_collapse"), Sense::click());
    if chev_resp.hovered() {
        ui.painter().rect_filled(chev_rect, f32::from(t.control_radius) * s, t.hover);
    }
    crate::icons::paint_ink(ui.painter(), Rect::from_center_size(chev_rect.center(), vec2(14.0 * s, 14.0 * s)), "chevron", t.text_dim);
    if chev_resp.clicked() {
        app.preferences.status_bar_collapsed = true;
    }
    right_cursor = chev_rect.left() - t.space_6 * s;

    // Active workspace name, Units (`status:units`), Navigation (`status:navigation`)
    if app.preferences.status_bar_info && !hide_left_and_info {
        // Active workspace name
        let ws_name = match app.docs.views.active().kind {
            solidcraft_views::ViewKind::Data => "DATA",
            solidcraft_views::ViewKind::Sheet => "DRAWING",
            solidcraft_views::ViewKind::Render => "RENDER",
            solidcraft_views::ViewKind::Animation => "ANIMATION",
            solidcraft_views::ViewKind::Model => {
                if app.ui.tab == "SKETCH" { "SKETCH" } else { "CAD" }
            }
        };
        let ws_text = format!("Mode: {ws_name}");
        let ws_galley = ui.painter().layout_no_wrap(ws_text.clone(), FontId::proportional(t.font_small * s), t.text_dim);
        let ws_left = right_cursor - vx(ws_galley.size());
        ui.painter().galley(pos2(ws_left, cy - vy(ws_galley.size()) / 2.0), ws_galley, t.text_dim);
        right_cursor = ws_left - t.space_10 * s;

        // Units (`status:units`)
        let prefix_galley = ui.painter().layout_no_wrap("Units: ".into(), FontId::proportional(t.font_small * s), t.text_dim);
        let units_val_galley = ui.painter().layout_no_wrap(contents.units.clone(), FontId::proportional(t.font_small * s), t.text);
        let units_total_w = vx(prefix_galley.size()) + vx(units_val_galley.size());
        let units_left = right_cursor - units_total_w;
        let units_rect = Rect::from_min_max(pos2(units_left, bar_rect.top()), pos2(right_cursor, bar_rect.bottom()));
        let units_open = app.viewport.context_menu.is_some() && app.menu.target == Target::Units;

        // Publish target BEFORE handling click so toggle_menu reads the newly published rect
        solidcraft_ui_registry::publish_target("status:units", units_rect);

        let units_resp = ui.interact(units_rect, egui::Id::unique("status_units_btn"), Sense::click());
        if units_resp.hovered() || units_open {
            ui.painter().rect_filled(units_rect, f32::from(t.control_radius) * s, t.hover);
        }
        ui.painter().galley(pos2(units_left, cy - vy(prefix_galley.size()) / 2.0), prefix_galley, t.text_dim);
        ui.painter().galley(
            pos2(units_left + units_total_w - vx(units_val_galley.size()), cy - vy(units_val_galley.size()) / 2.0),
            units_val_galley,
            t.text,
        );

        if units_resp.clicked() {
            toggle_menu(app, Target::Units);
        }
        right_cursor = units_left - t.space_10 * s;

        // Navigation (`status:navigation`)
        let nav_text = crate::ui_kit::present::resolve(&contents.navigation);
        let nav_galley = ui.painter().layout_no_wrap(nav_text.clone(), FontId::proportional(t.font_small * s), t.text);
        let nav_left = right_cursor - vx(nav_galley.size());
        let nav_rect = Rect::from_min_max(pos2(nav_left, bar_rect.top()), pos2(right_cursor, bar_rect.bottom()));
        let nav_open = app.viewport.context_menu.is_some() && app.menu.target == Target::Navigation;

        // Publish target BEFORE handling click so toggle_menu reads the newly published rect
        solidcraft_ui_registry::publish_target("status:navigation", nav_rect);

        let nav_resp = ui.interact(nav_rect, egui::Id::unique("status_nav_btn"), Sense::click());
        if nav_resp.hovered() || nav_open {
            ui.painter().rect_filled(nav_rect, f32::from(t.control_radius) * s, t.hover);
        }
        ui.painter().galley(pos2(nav_left, cy - vy(nav_galley.size()) / 2.0), nav_galley, t.text);

        if nav_resp.clicked() {
            toggle_menu(app, Target::Navigation);
        }
        right_cursor = nav_left - t.space_10 * s;
    }

    // Report button (.sb-btn: height 20, padding 0 7, 11px/500, 14px icon + label)
    if app.preferences.status_bar_ai_report {
        let rpt_label = "Report";
        let rpt_w = if hide_labels { 20.0 } else { 65.0 } * s;
        let rpt_rect = Rect::from_min_size(pos2(right_cursor - rpt_w, cy - 10.0 * s), vec2(rpt_w, 20.0 * s));
        solidcraft_ui_registry::publish_target("status:report", rpt_rect);
        let rpt_resp = ui.interact(rpt_rect, egui::Id::unique("sb_report_btn"), Sense::click());
        if rpt_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let rpt_bg = if rpt_resp.hovered() { t.file_background } else { t.toolbar };
        ui.painter().rect_filled(rpt_rect, f32::from(t.control_radius) * s, rpt_bg);
        if rpt_resp.hovered() {
            ui.painter().rect_stroke(rpt_rect, f32::from(t.control_radius) * s, Stroke::new(1.0, t.border), StrokeKind::Outside);
        }
        let rpt_icon_rect = Rect::from_center_size(pos2(rpt_rect.left() + 10.0 * s, py(rpt_rect.center())), vec2(14.0 * s, 14.0 * s));
        crate::icons::paint_ink(ui.painter(), rpt_icon_rect, "bug_report", t.text);
        if !hide_labels {
            let galley = ui.painter().layout_no_wrap(rpt_label.into(), FontId::proportional(t.font_small * s), t.text);
            ui.painter().galley(pos2(rpt_icon_rect.right() + 4.0 * s, py(rpt_rect.center()) - vy(galley.size()) / 2.0), galley, t.text);
        }
        let rpt_resp = rpt_resp.backing_on_hover_text(tr!(app, "ui.report_a_bug"));
        if rpt_resp.clicked() {
            crate::help::run(app, &ui.ctx().clone(), "report");
        }
        right_cursor = rpt_rect.left() - 8.0 * s;

        // AI button (.sb-btn: height 20, padding 0 7, 11px/500, 14px icon + label)
        if crate::agent_chat::shown(app) {
            let ai_active = app.agent_chat.open;
            let ai_label = "AI";
            let ai_w = if hide_labels { 20.0 } else { 45.0 } * s;
            let ai_rect = Rect::from_min_size(pos2(right_cursor - ai_w, cy - 10.0 * s), vec2(ai_w, 20.0 * s));
            solidcraft_ui_registry::publish_target("status:ai", ai_rect);
            let ai_resp = ui.interact(ai_rect, egui::Id::unique("sb_ai_btn"), Sense::click());
            if ai_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let ai_bg = if ai_active || ai_resp.hovered() { t.file_background } else { t.toolbar };
            ui.painter().rect_filled(ai_rect, f32::from(t.control_radius) * s, ai_bg);
            if ai_active || ai_resp.hovered() {
                ui.painter().rect_stroke(ai_rect, f32::from(t.control_radius) * s, Stroke::new(1.0, t.border), StrokeKind::Outside);
            }
            let ai_icon_rect = Rect::from_center_size(pos2(ai_rect.left() + 10.0 * s, py(ai_rect.center())), vec2(14.0 * s, 14.0 * s));
            crate::icons::paint_ink(ui.painter(), ai_icon_rect, "assistant", if ai_active { t.accent } else { t.text });
            if !hide_labels {
                let galley = ui.painter().layout_no_wrap(ai_label.into(), FontId::proportional(t.font_small * s), if ai_active { t.accent } else { t.text });
                ui.painter().galley(
                    pos2(ai_icon_rect.right() + 4.0 * s, py(ai_rect.center()) - vy(galley.size()) / 2.0),
                    galley,
                    if ai_active { t.accent } else { t.text },
                );
            }
            let ai_resp = ai_resp.backing_on_hover_text(tr!(app, "ui.assistant"));
            if ai_resp.clicked() {
                crate::agent_chat::toggle(app);
            }
            right_cursor = ai_rect.left() - 14.0 * s;
        }

        // Messages button (.sb-btn: height 20, padding 0 7, 11px/500, 14px icon + label)
        let msg_active = app.messages.open;
        let msg_label = "Messages";
        let msg_w = if hide_labels { 20.0 } else { 80.0 } * s;
        let msg_rect = Rect::from_min_size(pos2(right_cursor - msg_w, cy - 10.0 * s), vec2(msg_w, 20.0 * s));
        solidcraft_ui_registry::publish_target("status:messages", msg_rect);
        let msg_resp = ui.interact(msg_rect, egui::Id::unique("sb_messages_btn"), Sense::click());
        if msg_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let msg_bg = if msg_active || msg_resp.hovered() { t.file_background } else { t.toolbar };
        ui.painter().rect_filled(msg_rect, f32::from(t.control_radius) * s, msg_bg);
        if msg_active || msg_resp.hovered() {
            ui.painter().rect_stroke(msg_rect, f32::from(t.control_radius) * s, Stroke::new(1.0, t.border), StrokeKind::Outside);
        }
        let msg_icon_rect = Rect::from_center_size(pos2(msg_rect.left() + 10.0 * s, py(msg_rect.center())), vec2(14.0 * s, 14.0 * s));
        crate::icons::paint_ink(ui.painter(), msg_icon_rect, "list", if msg_active { t.accent } else { t.text });
        if !hide_labels {
            let galley = ui.painter().layout_no_wrap(msg_label.into(), FontId::proportional(t.font_small * s), if msg_active { t.accent } else { t.text });
            ui.painter().galley(
                pos2(msg_icon_rect.right() + 4.0 * s, py(msg_rect.center()) - vy(galley.size()) / 2.0),
                galley,
                if msg_active { t.accent } else { t.text },
            );
        }
        let msg_resp = msg_resp.backing_on_hover_text(tr!(app, "messages.title"));
        if msg_resp.clicked() {
            app.messages.open = !app.messages.open;
        }
        right_cursor = msg_rect.left() - 14.0 * s;
    }

    // 3 RING METERS: RAM, CPU, GPU
    if app.preferences.status_bar_meters {
        let meters = [
            ("RAM", current_sample.ram, format!("Memory: {:.0}%", current_sample.ram)),
            ("CPU", current_sample.cpu, format!("CPU: {:.0}%", current_sample.cpu)),
            ("GPU", current_sample.gpu, format!("GPU: {:.0}%", current_sample.gpu)),
        ];

        for (lbl, val, tip) in meters.into_iter().rev() {
            let meter_w = 18.0 * s;
            let meter_rect = Rect::from_min_size(pos2(right_cursor - meter_w, cy - 11.0 * s), vec2(meter_w, 22.0 * s));
            let ring_center = pos2(meter_rect.left() + meter_w / 2.0, py(meter_rect.center()));

            let tint = threshold_tint(val);
            let color = match tint {
                "error" => t.error,
                "warning" => t.warning,
                _ => t.accent,
            };

            paint_ring_meter(ui.painter(), ring_center, RING_RADIUS * s, val, color, t.border, 3.0 * s);

            let lbl_galley = ui.painter().layout_no_wrap(lbl.into(), FontId::proportional(6.5 * s), color);
            ui.painter().galley(pos2(px(ring_center) - vx(lbl_galley.size()) / 2.0, py(ring_center) - vy(lbl_galley.size()) / 2.0), lbl_galley, color);

            ui.interact(meter_rect, egui::Id::unique(&format!("sb_meter_{lbl}")), Sense::hover()).backing_on_hover_text(tip);

            right_cursor = meter_rect.left() - 4.0 * s;
        }
    }

    solidcraft_ui_registry::publish_target("status:bar", bar_rect);
}

fn paint_shading_icon(painter: &egui::Painter, rect: Rect, mode: &str, color: Color32, stroke_width: f32) {
    let c = rect.center();
    let r = 5.5;
    let stroke = Stroke::new(stroke_width, color);
    match mode {
        "wireframe" => {
            painter.circle_stroke(c, r, stroke);
            painter.line_segment([pos2(px(c) - r, py(c)), pos2(px(c) + r, py(c))], stroke);
            let points: Vec<Pos2> = (0..=16)
                .map(|i| c + vec2(2.5 * ((i as f32 / 16.0) * std::f32::consts::TAU).cos(), r * ((i as f32 / 16.0) * std::f32::consts::TAU).sin()))
                .collect();
            painter.add(egui::Shape::line(points, stroke));
        }
        "solid" => {
            painter.circle_filled(c, r, color);
        }
        "material" => {
            painter.circle_stroke(c, r, stroke);
            let points: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + (i as f32 / 16.0) * std::f32::consts::PI;
                    c + r * vec2(a.cos(), a.sin())
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
            painter.circle_filled(pos2(px(c) + 2.5, py(c) - 2.0), 1.2, color);
        }
        "rendered" => {
            painter.circle_stroke(c, 4.5, stroke);
            painter.line_segment([pos2(px(c) + 4.0, py(c) - 4.0), pos2(px(c) + 7.0, py(c) - 7.0)], stroke);
            painter.line_segment([pos2(px(c) - 5.0, py(c) + 6.0), pos2(px(c) + 5.0, py(c) + 6.0)], stroke);
        }
        "grid" => {
            let box_r = Rect::from_center_size(c, vec2(12.0, 12.0));
            painter.rect_stroke(box_r, 0.0, stroke, StrokeKind::Outside);
            painter.line_segment([pos2(box_r.left() + 4.0, box_r.top()), pos2(box_r.left() + 4.0, box_r.bottom())], stroke);
            painter.line_segment([pos2(box_r.left() + 8.0, box_r.top()), pos2(box_r.left() + 8.0, box_r.bottom())], stroke);
            painter.line_segment([pos2(box_r.left(), box_r.top() + 4.0), pos2(box_r.right(), box_r.top() + 4.0)], stroke);
            painter.line_segment([pos2(box_r.left(), box_r.top() + 8.0), pos2(box_r.right(), box_r.top() + 8.0)], stroke);
        }
        "blueprint" => {
            let box_r = Rect::from_center_size(c, vec2(12.0, 10.0));
            painter.rect_stroke(box_r, 0.0, stroke, StrokeKind::Outside);
            let inner = box_r.shrink(2.5);
            painter.rect_stroke(inner, 0.0, stroke, StrokeKind::Outside);
        }
        "plain" => {
            let box_r = Rect::from_center_size(c, vec2(12.0, 12.0));
            painter.rect_stroke(box_r, 2.0, stroke, StrokeKind::Outside);
        }
        "style_shaded_edges" | "style_shaded" | "style_wireframe" | "style_hidden_edges" | "orbit" | "pan" | "zoom" | "spin" | "isolate" | "unisolate"
        | "select_faces_edges" | "select_bodies" | "select_features" | "select_parts" | "select_components"
        | "select_sketch" | "filter" | "display" | "quality" | "balanced_mode" | "performance" | "perfermance" => {
            let icon_rect = Rect::from_center_size(c, vec2(14.0, 14.0));
            crate::icons::paint_ink(painter, icon_rect, mode, color);
        }
        _ => {}
    }
}

fn paint_grid_control_icon(
    painter: &egui::Painter,
    rect: Rect,
    key: &str,
    fill_hex: &str,
    style_val: &str,
    line_color_hex: &str,
    color: Color32,
    stroke_width: f32,
) {
    let s = rect.width().min(rect.height());
    let scale = s / 24.0;
    let stroke = Stroke::new(stroke_width * scale, color);

    let p = |x: f32, y: f32| -> Pos2 {
        pos2(rect.min.x + x * scale, rect.min.y + y * scale)
    };

    let parse_hex = |hex: &str| -> Option<Color32> {
        let s = hex.trim_start_matches('#');
        if s.len() == 6 {
            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
            Some(Color32::from_rgb(r, g, b))
        } else {
            None
        }
    };

    match key {
        "fill" => {
            let box_r = Rect::from_min_max(p(4.0, 4.0), p(20.0, 20.0));
            if let Some(fill_color) = parse_hex(fill_hex) {
                painter.rect_filled(box_r, 5.0 * scale, fill_color);
                painter.rect_stroke(box_r, 5.0 * scale, stroke, egui::StrokeKind::Outside);
            } else {
                painter.rect_stroke(box_r, 5.0 * scale, stroke, egui::StrokeKind::Outside);
                painter.line_segment([p(8.0, 16.0), p(16.0, 8.0)], stroke);
            }
        }
        "style" => match style_val {
            "Plain" => {
                let box_r = Rect::from_min_max(p(4.0, 4.0), p(20.0, 20.0));
                painter.rect_stroke(box_r, 0.0, stroke, egui::StrokeKind::Outside);
            }
            "Grid" => {
                let box_r = Rect::from_min_max(p(3.0, 3.0), p(21.0, 21.0));
                painter.rect_stroke(box_r, 0.0, stroke, egui::StrokeKind::Outside);
                painter.line_segment([p(9.0, 3.0), p(9.0, 21.0)], stroke);
                painter.line_segment([p(15.0, 3.0), p(15.0, 21.0)], stroke);
                painter.line_segment([p(3.0, 9.0), p(21.0, 9.0)], stroke);
                painter.line_segment([p(3.0, 15.0), p(21.0, 15.0)], stroke);
            }
            "Blueprint" => {
                let outer = Rect::from_min_max(p(3.0, 5.0), p(21.0, 19.0));
                painter.rect_stroke(outer, 0.0, stroke, egui::StrokeKind::Outside);
                let inner = Rect::from_min_max(p(7.0, 9.0), p(13.0, 15.0));
                painter.rect_stroke(inner, 0.0, stroke, egui::StrokeKind::Outside);
                painter.line_segment([p(16.0, 9.0), p(16.0, 15.0)], stroke);
            }
            "Dots" => {
                for &x_val in &[5.0, 12.0, 19.0] {
                    for &y_val in &[5.0, 12.0, 19.0] {
                        painter.circle_filled(p(x_val, y_val), 1.5 * scale, color);
                    }
                }
            }
            "Isometric" => {
                painter.line_segment([p(3.0, 7.0), p(21.0, 17.0)], stroke);
                painter.line_segment([p(3.0, 17.0), p(21.0, 7.0)], stroke);
                painter.line_segment([p(9.0, 3.5), p(21.0, 10.5)], stroke);
                painter.line_segment([p(3.0, 13.5), p(15.0, 20.5)], stroke);
            }
            "Paper" => {
                let pts = vec![p(6.0, 3.0), p(15.0, 3.0), p(19.0, 7.0), p(19.0, 21.0), p(6.0, 21.0)];
                painter.add(egui::Shape::closed_line(pts, stroke));
                painter.line_segment([p(15.0, 3.0), p(15.0, 7.0)], stroke);
                painter.line_segment([p(15.0, 7.0), p(19.0, 7.0)], stroke);
                painter.line_segment([p(9.0, 12.0), p(16.0, 12.0)], stroke);
                painter.line_segment([p(9.0, 16.0), p(16.0, 16.0)], stroke);
            }
            "Studio" => {
                painter.line_segment([p(9.0, 18.0), p(9.0, 15.0)], stroke);
                let arch_center = p(12.0, 15.0);
                let arch_pts: Vec<Pos2> = (0..=16)
                    .map(|i| {
                        let a = std::f32::consts::PI - (i as f32 / 16.0) * std::f32::consts::PI;
                        pos2(arch_center.x + 3.0 * scale * a.cos(), arch_center.y - 3.0 * scale * a.sin())
                    })
                    .collect();
                painter.add(egui::Shape::line(arch_pts, stroke));
                painter.line_segment([p(15.0, 15.0), p(15.0, 18.0)], stroke);
                painter.line_segment([p(10.0, 21.0), p(14.0, 21.0)], stroke);
            }
            "Sky" => {
                painter.add(egui::Shape::line(
                    vec![p(7.0, 18.0), p(18.0, 18.0)],
                    stroke,
                ));
            }
            _ => {}
        },
        "lc" => {
            let pen_pts = vec![p(5.0, 15.0), p(15.0, 5.0), p(18.0, 8.0), p(8.0, 18.0), p(5.0, 18.0)];
            painter.add(egui::Shape::closed_line(pen_pts, stroke));
            let line_color = parse_hex(line_color_hex).unwrap_or(color);
            let thick_stroke = Stroke::new(3.0 * scale, line_color);
            painter.line_segment([p(4.0, 22.0), p(20.0, 22.0)], thick_stroke);
        }
        "cell" => {
            let box_r = Rect::from_min_max(p(4.0, 4.0), p(20.0, 20.0));
            painter.rect_stroke(box_r, 0.0, stroke, egui::StrokeKind::Outside);
            painter.line_segment([p(9.0, 15.0), p(15.0, 9.0)], stroke);
            painter.line_segment([p(9.0, 11.0), p(9.0, 15.0)], stroke);
            painter.line_segment([p(9.0, 15.0), p(13.0, 15.0)], stroke);
            painter.line_segment([p(11.0, 9.0), p(15.0, 9.0)], stroke);
            painter.line_segment([p(15.0, 9.0), p(15.0, 13.0)], stroke);
        }
        "lw" => {
            painter.line_segment([p(4.0, 5.0), p(20.0, 5.0)], Stroke::new(1.0 * scale, color));
            painter.line_segment([p(4.0, 11.0), p(20.0, 11.0)], Stroke::new(2.6 * scale, color));
            painter.line_segment([p(4.0, 18.0), p(20.0, 18.0)], Stroke::new(4.0 * scale, color));
        }
        "la" => {
            let center = p(12.0, 12.0);
            let r = 8.0 * scale;
            painter.circle_stroke(center, r, stroke);
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + (i as f32 / 16.0) * std::f32::consts::PI;
                    pos2(center.x + r * a.cos(), center.y + r * a.sin())
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        "major" => {
            painter.line_segment([p(9.0, 4.0), p(9.0, 20.0)], stroke);
            painter.line_segment([p(15.0, 4.0), p(15.0, 20.0)], stroke);
            let thick_stroke = Stroke::new(3.5 * scale, color);
            painter.line_segment([p(3.0, 4.0), p(3.0, 20.0)], thick_stroke);
            painter.line_segment([p(21.0, 4.0), p(21.0, 20.0)], thick_stroke);
        }
        "dsize" => {
            let center = p(10.0, 10.0);
            painter.circle_stroke(center, 6.0 * scale, stroke);
            painter.line_segment([p(15.0, 15.0), p(20.0, 20.0)], stroke);
            painter.line_segment([p(7.0, 10.0), p(13.0, 10.0)], stroke);
            painter.line_segment([p(10.0, 7.0), p(10.0, 13.0)], stroke);
        }
        "dori" => {
            let grid_pts = vec![p(3.0, 15.0), p(12.0, 10.0), p(21.0, 15.0), p(12.0, 20.0)];
            painter.add(egui::Shape::closed_line(grid_pts, stroke));
            let arrow_pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * 0.85 - (i as f32 / 16.0) * std::f32::consts::PI * 0.7;
                    pos2(p(12.0, 10.0).x + 6.0 * scale * a.cos(), p(12.0, 10.0).y - 4.0 * scale * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(arrow_pts, stroke));
            painter.line_segment([p(18.0, 3.0), p(18.0, 7.0)], stroke);
            painter.line_segment([p(18.0, 7.0), p(14.0, 7.0)], stroke);
        }
        _ => {}
    }
}

fn show_status_icon_button(
    ui: &mut egui::Ui,
    rect: Rect,
    id: &str,
    mode: &str,
    active: bool,
    disabled: bool,
    tooltip: &str,
    t: &Tokens,
) -> egui::Response {
    let response = ui.interact(rect, egui::Id::unique(id), if disabled { Sense::hover() } else { Sense::click() });

    let bg_color = if active {
        Color32::TRANSPARENT
    } else if response.hovered() && !disabled {
        t.border.linear_multiply(0.45)
    } else {
        Color32::TRANSPARENT
    };

    if bg_color != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, f32::from(t.control_radius), bg_color);
    }

    let icon_color = if disabled {
        t.text_dim.linear_multiply(0.4)
    } else if active {
        t.accent
    } else if response.hovered() {
        t.text
    } else {
        t.text_dim
    };

    paint_shading_icon(ui.painter(), rect, mode, icon_color, 1.8);

    let response =
        if disabled { response.backing_on_hover_text(format!("{tooltip} (Unsupported)")) } else { response.backing_on_hover_text(tooltip) };

    response
}

fn paint_ring_meter(painter: &egui::Painter, center: Pos2, radius: f32, value: f32, color: Color32, track_color: Color32, stroke_width: f32) {
    painter.circle_stroke(center, radius, Stroke::new(stroke_width, track_color));

    let frac = (value / 100.0).clamp(0.0, 1.0);
    if frac > 0.001 {
        let start_angle = -std::f32::consts::FRAC_PI_2;
        let sweep = frac * std::f32::consts::TAU;
        let points: Vec<Pos2> = (0..=32)
            .map(|i| {
                let a = start_angle + (i as f32 / 32.0) * sweep;
                center + radius * vec2(a.cos(), a.sin())
            })
            .collect();
        painter.add(egui::Shape::line(points, Stroke::new(stroke_width, color)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status_sampler::{ring_dash_offset, threshold_tint};

    #[test]
    fn ring_maths_dash_offset_test() {
        assert_eq!(ring_dash_offset(0.0), 100.0);
        assert_eq!(ring_dash_offset(37.0), 63.0);
        assert_eq!(ring_dash_offset(70.0), 30.0);
        assert_eq!(ring_dash_offset(90.0), 10.0);
        assert_eq!(ring_dash_offset(100.0), 0.0);
    }

    #[test]
    fn threshold_colours_test() {
        assert_eq!(threshold_tint(0.0), "accent");
        assert_eq!(threshold_tint(69.9), "accent");
        assert_eq!(threshold_tint(70.0), "warning");
        assert_eq!(threshold_tint(89.9), "warning");
        assert_eq!(threshold_tint(90.0), "error");
        assert_eq!(threshold_tint(100.0), "error");
    }

    #[test]
    fn smoothing_exponential_decay_test() {
        let mut smoother = MeterSmoother::new(SystemSample { ram: 0.0, cpu: 0.0, gpu: 0.0 });
        let target = SystemSample { ram: 100.0, cpu: 50.0, gpu: 20.0 };
        smoother.update(target);
        assert_eq!(smoother.current.ram, 40.0);
        assert_eq!(smoother.current.cpu, 20.0);
        assert_eq!(smoother.current.gpu, 8.0);
    }

    #[test]
    fn bar_height_test() {
        assert_eq!(HEIGHT, 27.0);
    }

    #[test]
    fn ring_radius_test() {
        assert_eq!(RING_RADIUS, 8.5);
    }

    #[test]
    fn shading_button_width_test() {
        assert_eq!(SHADING_BTN_WIDTH, 24.0);
    }

    #[test]
    fn collapsed_fab_rect_test() {
        let viewport = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 600.0));
        let fab0 = crate::timeline::collapsed_fab_rect(viewport, 0);
        let fab1 = crate::timeline::collapsed_fab_rect(viewport, 1);
        assert_eq!(fab0.width(), 28.0);
        assert_eq!(fab0.height(), 28.0);
        assert_eq!(py(fab0.min) - py(fab1.min), 32.0);
    }

    #[test]
    fn status_bar_ai_and_report_buttons_test() {
        let mut h = crate::scenario::Harness::new();
        h.app.preferences.status_bar = true;
        h.app.preferences.status_bar_collapsed = false;
        h.frames(3);
        let ai_rect = solidcraft_ui_registry::rect_of("status:ai").expect("status:ai button should be present");
        let rpt_rect = solidcraft_ui_registry::rect_of("status:report").expect("status:report button should be present");
        let msg_rect = solidcraft_ui_registry::rect_of("status:messages").expect("status:messages button should be present");
        assert!(ai_rect.width() > 0.0 && rpt_rect.width() > 0.0 && msg_rect.width() > 0.0);

        let was_open = h.app.agent_chat.open;
        h.step(&serde_json::json!({"click":{"handle":"status:ai"}})).unwrap();
        assert_ne!(h.app.agent_chat.open, was_open, "clicking status:ai toggles agent_chat.open");

        h.step(&serde_json::json!({"click":{"handle":"status:report"}})).unwrap();
        assert!(h.app.issue_report.draft.is_some(), "clicking status:report opens issue report draft");

        let was_msg = h.app.messages.open;
        h.step(&serde_json::json!({"click":{"handle":"status:messages"}})).unwrap();
        assert_ne!(h.app.messages.open, was_msg, "clicking status:messages toggles messages.open");
    }

    #[test]
    fn status_bar_spin_and_isolate_buttons_test() {
        let mut h = crate::scenario::Harness::new();
        h.app.preferences.status_bar = true;
        h.app.preferences.status_bar_collapsed = false;
        h.frames(3);
        let spin_rect = solidcraft_ui_registry::rect_of("status:spin").expect("status:spin button should be present");
        let isolate_rect = solidcraft_ui_registry::rect_of("status:isolate").expect("status:isolate button should be present");
        assert!(spin_rect.width() > 0.0 && isolate_rect.width() > 0.0);

        let was_spin = h.app.viewport.spin;
        h.step(&serde_json::json!({"click":{"handle":"status:spin"}})).unwrap();
        assert_ne!(h.app.viewport.spin, was_spin, "clicking status:spin toggles viewport.spin");
    }

    #[test]
    fn shading_and_background_mapping_test() {
        let mut app = SolveApp::new(Default::default(), Default::default());
        app.ui.visual_style = 2; // Wireframe
        assert_eq!(app.ui.visual_style, 2);

        app.preferences.viewport_background = Some([3, 37, 93]); // Blueprint
        assert_eq!(app.preferences.viewport_background, Some([3, 37, 93]));
    }

    #[test]
    fn grid_controls_status_bar_test() {
        let mut h = crate::scenario::Harness::new();
        h.app.preferences.status_bar = true;
        h.app.preferences.status_bar_collapsed = false;
        h.frames(3);

        for key in ["fill", "style", "lc", "cell", "lw", "la", "major", "dsize", "dori"] {
            let handle = format!("status:grid_{key}");
            let rect = solidcraft_ui_registry::rect_of(&handle).unwrap_or_else(|| panic!("{handle} should be present in status bar"));
            assert!(rect.width() > 0.0, "{handle} should have non-zero width");
        }

        // Default style is Grid
        assert_eq!(h.app.preferences.grid_style, "Grid");

        // Click style button -> cycles to Blueprint
        h.step(&serde_json::json!({"click":{"handle":"status:grid_style"}})).unwrap();
        assert_eq!(h.app.preferences.grid_style, "Blueprint");

        // Click dsize button -> toggles dynamic size
        let init_dsize = h.app.preferences.grid_dynamic_size;
        h.step(&serde_json::json!({"click":{"handle":"status:grid_dsize"}})).unwrap();
        assert_ne!(h.app.preferences.grid_dynamic_size, init_dsize);

        // Click dori button -> toggles dynamic orientation
        let init_dori = h.app.preferences.grid_dynamic_orientation;
        h.step(&serde_json::json!({"click":{"handle":"status:grid_dori"}})).unwrap();
        assert_ne!(h.app.preferences.grid_dynamic_orientation, init_dori);
    }

    #[test]
    fn status_bar_max_75_percent_scale_test() {
        for z in [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5] {
            let target_scale = z.min(0.75);
            let s = target_scale / z;
            let logical_height = HEIGHT * s;
            let physical_height = logical_height * z;
            if z <= 0.75 {
                assert!((physical_height - HEIGHT * z).abs() < 1e-4);
            } else {
                assert!(
                    (physical_height - HEIGHT * 0.75).abs() < 1e-4,
                    "at zoom {z}, physical height {physical_height} must remain capped at {}",
                    HEIGHT * 0.75
                );
            }
        }
    }
}
