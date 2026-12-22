//! GridCraft DATA module integration workspace for TANIT.
//! Renders native spreadsheet grid with infinite virtualized scrolling, formula bar,
//! complete GridCraft ribbons for all tabs, and live bidirectional CAD parameter synchronization.

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, pos2, vec2};
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Sheet};
use std::sync::Arc;
use tanit_theme::Tokens;
use tanit_views::ViewKind;

use crate::SolveApp;
use crate::ui_kit::BackingTooltipExt as _;

#[derive(Clone, Debug)]
pub struct DataWorkspaceState {
    pub selected_cell: CellRef,
    pub formula_text: String,
    pub active_tab: String,
    pub is_editing: bool,
    pub zoom_level: f32,
    pub params_synced: bool,
    pub show_browser: bool,
    pub col_widths: std::collections::BTreeMap<u32, f32>,
    pub row_heights: std::collections::BTreeMap<u32, f32>,
    // View Options
    pub show_ruler: bool,
    pub show_formula_bar: bool,
    pub show_gridlines: bool,
    pub show_headings: bool,
    pub show_animations: bool,
    pub display_theme: String,
    pub interface_size: String,
    pub interface_lang: String,
}

impl Default for DataWorkspaceState {
    fn default() -> Self {
        Self {
            selected_cell: CellRef::new(4, 2), // Row 5, Col C (0-indexed: row 4, col 2 -> C5)
            formula_text: String::new(),
            active_tab: "Home".into(),
            is_editing: false,
            zoom_level: 1.0,
            params_synced: false,
            show_browser: true,
            col_widths: Default::default(),
            row_heights: Default::default(),
            show_ruler: true,
            show_formula_bar: true,
            show_gridlines: true,
            show_headings: true,
            show_animations: true,
            display_theme: "Dark".into(),
            interface_size: "Auto".into(),
            interface_lang: "English".into(),
        }
    }
}

/// Converts column index `col` (0-based) to Excel-style column name (`0 -> A`, `25 -> Z`, `26 -> AA`, etc.).
pub fn col_to_name(mut col: u32) -> String {
    let mut name = String::new();
    loop {
        let rem = (col % 26) as u8;
        name.insert(0, (b'A' + rem) as char);
        if col < 26 {
            break;
        }
        col = col / 26 - 1;
    }
    name
}

/// Return a mutable reference to the active DATA document's workbook (or fall back to the
/// CAD document's embedded spreadsheet when no DATA project document is active).
pub(crate) fn active_workbook_mut(app: &mut SolveApp) -> &mut gridcraft_model::Workbook {
    let active_is_data = app.project.active_document().is_some_and(|d| d.environment == tanit_engine::doc::project_model::EnvironmentKind::Data);
    if active_is_data
        && let Some(doc) = app.project.active_document_mut()
        && let Some(wb) = doc.workbook_mut()
    {
        return wb;
    }
    Arc::make_mut(&mut app.session.doc).ensure_spreadsheet()
}

pub(crate) fn active_workbook(app: &SolveApp) -> Option<&gridcraft_model::Workbook> {
    if let Some(doc) = app.project.active_document()
        && doc.environment == tanit_engine::doc::project_model::EnvironmentKind::Data
        && let Some(wb) = doc.workbook()
    {
        return Some(wb.as_ref());
    }
    app.session.doc.spreadsheet.as_deref()
}

pub fn show(app: &mut SolveApp, ui: &mut egui::Ui) {
    if app.docs.views.active().kind != ViewKind::Data {
        return;
    }

    let tk = Tokens::get();
    let full_rect = ui.max_rect();
    let cards = crate::toolbar::shell_cards(app, full_rect);
    let top_y = if cards.bottom > full_rect.min.y { cards.bottom } else { full_rect.min.y };
    let bottom_y = if crate::status_bar::shown(app) {
        let z = ui.ctx().zoom_factor();
        let scale = z.min(0.75);
        let sb_scale = scale / z;
        let sb_height = (crate::status_bar::height(app) * sb_scale).min(full_rect.height().max(0.0));
        full_rect.max.y - sb_height
    } else {
        full_rect.max.y
    };
    let rect = Rect::from_min_max(egui::pos2(full_rect.min.x, top_y), egui::pos2(full_rect.max.x, bottom_y));
    ui.allocate_rect(rect, Sense::hover());

    let mut state = app.data_workspace_state.take().unwrap_or_default();

    // Auto-populate CAD parameters into spreadsheet if not yet synced
    if !state.params_synced {
        sync_cad_parameters_to_sheet(app);
        state.params_synced = true;
    }

    let wb = active_workbook_mut(app);

    if wb.sheets.is_empty() {
        wb.sheets.push(Arc::new(Sheet::new("Sheet1")));
    }

    let active_sheet_idx = wb.active_sheet.get().min(wb.sheets.len().saturating_sub(1));
    let sheet_arc = &wb.sheets[active_sheet_idx];

    // Sync formula text if not currently editing
    if !state.is_editing {
        state.formula_text = sheet_arc.input_text(state.selected_cell);
    }

    let mut builder = egui::UiBuilder::new();
    builder.max_rect = Some(rect);
    let mut main_ui = ui.new_child(builder);

    main_ui.painter().rect_filled(rect, 0.0, tk.panel);

    let formula_bar_height = if state.show_formula_bar { 28.0 } else { 0.0 };

    let formula_rect = Rect::from_min_size(rect.min, vec2(rect.width(), formula_bar_height));
    let grid_and_browser_rect = Rect::from_min_max(rect.min + vec2(0.0, formula_bar_height), rect.max);

    let (browser_rect, grid_rect) = if state.show_browser {
        let browser_w = 260.0_f32.min(grid_and_browser_rect.width() * 0.3);
        let b_rect =
            Rect::from_min_max(grid_and_browser_rect.min, egui::pos2(grid_and_browser_rect.min.x + browser_w, grid_and_browser_rect.bottom()));
        let g_rect = Rect::from_min_max(egui::pos2(grid_and_browser_rect.min.x + browser_w, grid_and_browser_rect.min.y), grid_and_browser_rect.max);
        (Some(b_rect), g_rect)
    } else {
        (None, grid_and_browser_rect)
    };

    // 1. GridCraft Formula Bar & Name Box
    let mut value_changed = false;
    if state.show_formula_bar {
        render_formula_bar(app, &mut main_ui, formula_rect, &mut state, &mut value_changed, &tk);
    }

    // 2. Original Browser Tree Pane (stacked/snapped to the left side)
    if let Some(b_rect) = browser_rect {
        let mut browser_builder = egui::UiBuilder::new();
        browser_builder.max_rect = Some(b_rect);
        let mut browser_ui = main_ui.new_child(browser_builder);
        browser_ui.painter().rect_filled(b_rect, 0.0, tk.panel);
        browser_ui.painter().line_segment([b_rect.right_top(), b_rect.right_bottom()], Stroke::new(1.0, tk.border));

        egui::ScrollArea::vertical().id_salt("data_browser_scroll").show(&mut browser_ui, |ui| {
            ui.add_space(4.0);
            crate::browser::panel_contents(app, ui);
        });
    }

    // 3. Native Spreadsheet Grid with Infinite Virtualized Scroll
    render_grid(app, &mut main_ui, grid_rect, &mut state, &mut value_changed, &tk);

    if value_changed {
        recalculate_and_sync(app, state.selected_cell);
    }

    app.data_workspace_state = Some(state);
}

/// Automatically populates existing CAD document parameters into Row 1..N of active sheet.
pub(crate) fn sync_cad_parameters_to_sheet(app: &mut SolveApp) {
    let (values_map, _) = app.session.doc.param_values();
    let params_clone = app.session.doc.params.clone();

    let wb = active_workbook_mut(app);
    if wb.sheets.is_empty() {
        wb.sheets.push(Arc::new(Sheet::new("Sheet1")));
    }
    let idx = wb.active_sheet.get().min(wb.sheets.len().saturating_sub(1));
    let sheet = Arc::make_mut(&mut wb.sheets[idx]);

    // Row 1: Headers
    sheet.set_value(CellRef::new(0, 0), Value::Text("Parameter".into()));
    sheet.set_value(CellRef::new(0, 1), Value::Text("Expression".into()));
    sheet.set_value(CellRef::new(0, 2), Value::Text("Value".into()));
    sheet.set_value(CellRef::new(0, 3), Value::Text("Unit".into()));
    sheet.set_value(CellRef::new(0, 4), Value::Text("Description".into()));

    // Rows 2..N: CAD Parameters
    for (i, param) in params_clone.iter().enumerate() {
        let r = (i + 1) as u32;
        sheet.set_value(CellRef::new(r, 0), Value::Text(param.name.clone().into()));
        sheet.set_value(CellRef::new(r, 1), Value::Text(param.expr.clone().into()));

        let eval_val = values_map.get(&param.name).map_or(Value::Empty, |pv| Value::Number(pv.v));
        sheet.set_value(CellRef::new(r, 2), eval_val);
        sheet.set_value(CellRef::new(r, 3), Value::Text(param.unit.clone().into()));
        sheet.set_value(CellRef::new(r, 4), Value::Text(param.comment.clone().into()));
    }
}

fn recalculate_and_sync(app: &mut SolveApp, cell: CellRef) {
    let wb = active_workbook_mut(app);
    let idx = wb.active_sheet.get().min(wb.sheets.len().saturating_sub(1));

    let (text, is_param_row) = {
        let sheet = &wb.sheets[idx];
        let txt = sheet.input_text(cell);
        let param_name_val = if cell.row > 0 && (cell.col == 1 || cell.col == 2) {
            match sheet.value(CellRef::new(cell.row, 0)) {
                Value::Text(ref t) => Some(t.to_string()),
                _ => None,
            }
        } else {
            None
        };
        (txt, param_name_val)
    };

    if text.starts_with('=') {
        let val = gridcraft_calc::evaluate(wb, idx, cell, &text);
        let sheet = Arc::make_mut(&mut wb.sheets[idx]);
        sheet.set_value(cell, val);
    }

    let param_update = if let Some(p_name) = is_param_row
        && !p_name.is_empty()
    {
        let unit_str = match wb.sheets[idx].value(CellRef::new(cell.row, 3)) {
            Value::Text(u) => Some(u.to_string()),
            _ => None,
        };
        let comment_str = match wb.sheets[idx].value(CellRef::new(cell.row, 4)) {
            Value::Text(c) => Some(c.to_string()),
            _ => None,
        };
        Some((p_name, text, unit_str, comment_str))
    } else {
        None
    };

    if let Some((p_name, text, unit_str, comment_str)) = param_update {
        let doc = Arc::make_mut(&mut app.session.doc);
        let _ = doc.set_param(&p_name, &text, unit_str.as_deref(), comment_str.as_deref());
    }

    let rev = app.session.revision;
    app.session.invalidate_view(rev);
}

fn set_cell_text(app: &mut SolveApp, cell_ref: CellRef, text: &str) {
    let wb = active_workbook_mut(app);
    let idx = wb.active_sheet.get().min(wb.sheets.len().saturating_sub(1));
    let sheet = Arc::make_mut(&mut wb.sheets[idx]);
    let parsed = gridcraft_core::parse::parse_input(text, wb.date_system);

    if text.starts_with('=') {
        sheet.set_cell(cell_ref, Cell::formula(Formula::new(text)));
    } else {
        sheet.set_value(cell_ref, parsed.value);
    }
}

fn render_formula_bar(app: &mut SolveApp, ui: &mut egui::Ui, rect: Rect, state: &mut DataWorkspaceState, value_changed: &mut bool, tk: &Tokens) {
    ui.painter().rect_filled(rect, 0.0, tk.toolbar);
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, tk.border));

    let cell_name = state.selected_cell.to_string();
    let mut builder = egui::UiBuilder::new();
    builder.max_rect = Some(rect);
    let mut f_ui = ui.new_child(builder);

    f_ui.horizontal(|ui| {
        ui.add_space(8.0);

        // Browser toggle button on the left of the cell name
        if ui.button(if state.show_browser { "Browser ▾" } else { "Browser ▸" }).backing_on_hover_text("Toggle Model Browser Tree").clicked() {
            state.show_browser = !state.show_browser;
        }
        ui.add_space(8.0);

        // Name Box Dropdown (e.g. Q8 ˅)
        let name_box_text = format!("{cell_name} ˅");
        ui.add_sized(vec2(60.0, 20.0), egui::Label::new(egui::RichText::new(&name_box_text).strong().color(tk.accent)));

        ui.painter().vline(ui.cursor().min.x, (rect.top() + 4.0)..=(rect.bottom() - 4.0), Stroke::new(1.0, tk.border));
        ui.add_space(4.0);

        if ui.button("✕").backing_on_hover_text("Cancel edit").clicked() {
            state.is_editing = false;
        }
        if ui.button("✓").backing_on_hover_text("Apply formula").clicked() {
            set_cell_text(app, state.selected_cell, &state.formula_text);
            state.is_editing = false;
            *value_changed = true;
        }
        ui.label(egui::RichText::new("fx").italics().strong().color(tk.text));
        ui.add_space(4.0);

        // Formula Edit Line
        let response = ui.add_sized(vec2(ui.available_width() - 10.0, 20.0), egui::TextEdit::singleline(&mut state.formula_text));

        if response.gained_focus() {
            state.is_editing = true;
        }

        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            set_cell_text(app, state.selected_cell, &state.formula_text);
            state.is_editing = false;
            *value_changed = true;
        }
    });
}

fn render_grid(app: &mut SolveApp, ui: &mut egui::Ui, rect: Rect, state: &mut DataWorkspaceState, value_changed: &mut bool, tk: &Tokens) {
    ui.painter().rect_filled(rect, 0.0, tk.panel);

    let default_col_w = (80.0 * state.zoom_level).max(40.0);
    let default_row_h = (22.0 * state.zoom_level).max(16.0);
    let header_w = 40.0;
    let header_h = 24.0;

    let default_wb;
    let wb = match active_workbook(app) {
        Some(wb) => wb,
        None => {
            default_wb = gridcraft_model::Workbook::default();
            &default_wb
        }
    };
    let active_sheet_idx = wb.active_sheet.get().min(wb.sheets.len().saturating_sub(1));
    let sheet = &wb.sheets[active_sheet_idx];

    // Handle Keyboard Navigation & In-Cell Editing Start
    ui.input(|i| {
        if !state.is_editing {
            if i.key_pressed(egui::Key::ArrowDown) {
                state.selected_cell = CellRef::new(state.selected_cell.row + 1, state.selected_cell.col);
            } else if i.key_pressed(egui::Key::ArrowUp) && state.selected_cell.row > 0 {
                state.selected_cell = CellRef::new(state.selected_cell.row - 1, state.selected_cell.col);
            } else if i.key_pressed(egui::Key::ArrowRight) {
                state.selected_cell = CellRef::new(state.selected_cell.row, state.selected_cell.col + 1);
            } else if i.key_pressed(egui::Key::ArrowLeft) && state.selected_cell.col > 0 {
                state.selected_cell = CellRef::new(state.selected_cell.row, state.selected_cell.col - 1);
            } else if i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::F2) {
                state.is_editing = true;
                state.formula_text = sheet.input_text(state.selected_cell);
            } else {
                for event in &i.events {
                    if let egui::Event::Text(text) = event
                        && !text.is_empty()
                        && text.chars().all(|c| !c.is_control())
                    {
                        state.is_editing = true;
                        state.formula_text = text.clone();
                        break;
                    }
                }
            }
        }
    });

    let mut pending_commit: Option<(CellRef, String)> = None;

    // Virtualized Infinite Scroll Area
    let total_virtual_cols: u32 = 16_384;
    let total_virtual_rows: u32 = 100_000;

    let max_cached_col = state.col_widths.keys().copied().max().unwrap_or(0);
    let mut total_w = 0.0;
    let cached_max = max_cached_col.min(total_virtual_cols);
    for i in 0..cached_max {
        total_w += *state.col_widths.get(&i).unwrap_or(&default_col_w);
    }
    total_w += (total_virtual_cols - cached_max) as f32 * default_col_w;

    let max_cached_row = state.row_heights.keys().copied().max().unwrap_or(0);
    let mut total_h = 0.0;
    let cached_max_r = max_cached_row.min(total_virtual_rows);
    for i in 0..cached_max_r {
        total_h += *state.row_heights.get(&i).unwrap_or(&default_row_h);
    }
    total_h += (total_virtual_rows - cached_max_r) as f32 * default_row_h;

    let content_size = vec2(header_w + total_w, header_h + total_h);

    let mut builder = egui::UiBuilder::new();
    builder.max_rect = Some(rect);
    let mut grid_child = ui.new_child(builder);

    egui::ScrollArea::both().id_salt("gridcraft_infinite_scroll").auto_shrink([false, false]).show(&mut grid_child, |ui| {
        ui.set_min_size(content_size);
        let view_rect = ui.clip_rect();
        let scroll_offset = vec2((view_rect.min.x - ui.min_rect().min.x).max(0.0), (view_rect.min.y - ui.min_rect().min.y).max(0.0));

        // Find start_col
        let mut start_col = 0;
        let mut accum_x = 0.0;
        while start_col < total_virtual_cols {
            let w = *state.col_widths.get(&start_col).unwrap_or(&default_col_w);
            if accum_x + w > scroll_offset.x {
                break;
            }
            accum_x += w;
            start_col += 1;
        }

        // Find start_row
        let mut start_row = 0;
        let mut accum_y = 0.0;
        while start_row < total_virtual_rows {
            let h = *state.row_heights.get(&start_row).unwrap_or(&default_row_h);
            if accum_y + h > scroll_offset.y {
                break;
            }
            accum_y += h;
            start_row += 1;
        }

        let mut end_col = start_col;
        let mut span_x = 0.0;
        while end_col < total_virtual_cols && span_x < view_rect.width() + 200.0 {
            span_x += *state.col_widths.get(&end_col).unwrap_or(&default_col_w);
            end_col += 1;
        }
        end_col = (end_col + 2).min(total_virtual_cols);

        let mut end_row = start_row;
        let mut span_y = 0.0;
        while end_row < total_virtual_rows && span_y < view_rect.height() + 200.0 {
            span_y += *state.row_heights.get(&end_row).unwrap_or(&default_row_h);
            end_row += 1;
        }
        end_row = (end_row + 2).min(total_virtual_rows);

        let origin = ui.min_rect().min;

        // Precompute visible column X positions
        let mut col_x = Vec::with_capacity((end_col - start_col) as usize);
        let mut cur_x = origin.x + header_w;
        for i in 0..start_col {
            cur_x += *state.col_widths.get(&i).unwrap_or(&default_col_w);
        }
        for c in start_col..end_col {
            col_x.push(cur_x);
            cur_x += *state.col_widths.get(&c).unwrap_or(&default_col_w);
        }

        // Precompute visible row Y positions
        let mut row_y = Vec::with_capacity((end_row - start_row) as usize);
        let mut cur_y = origin.y + header_h;
        for i in 0..start_row {
            cur_y += *state.row_heights.get(&i).unwrap_or(&default_row_h);
        }
        for r in start_row..end_row {
            row_y.push(cur_y);
            cur_y += *state.row_heights.get(&r).unwrap_or(&default_row_h);
        }

        // 1. Paint Cells in Visible Range
        for (r_idx, r) in (start_row..end_row).enumerate() {
            let y = row_y[r_idx];
            let rh = *state.row_heights.get(&r).unwrap_or(&default_row_h);

            for (c_idx, c) in (start_col..end_col).enumerate() {
                let cx = col_x[c_idx];
                let cw = *state.col_widths.get(&c).unwrap_or(&default_col_w);
                let cell_rect = Rect::from_min_size(pos2(cx, y), vec2(cw, rh));
                if !view_rect.intersects(cell_rect) {
                    continue;
                }

                let cell_ref = CellRef::new(r, c);
                let is_selected = state.selected_cell == cell_ref;
                let is_editing_this = is_selected && state.is_editing;

                let cell_response = ui.interact(cell_rect, ui.scope_id().with((r, c)), Sense::click());
                if cell_response.clicked() {
                    if is_selected && !state.is_editing {
                        state.is_editing = true;
                        state.formula_text = sheet.input_text(cell_ref);
                    } else {
                        if state.is_editing {
                            pending_commit = Some((state.selected_cell, state.formula_text.clone()));
                        }
                        state.selected_cell = cell_ref;
                        state.is_editing = false;
                        state.formula_text = sheet.input_text(cell_ref);
                    }
                }
                if cell_response.double_clicked() {
                    state.selected_cell = cell_ref;
                    state.is_editing = true;
                    state.formula_text = sheet.input_text(cell_ref);
                }

                let is_header_row = r == 0;

                if is_editing_this {
                    let edit_rect = cell_rect.shrink(2.0);
                    let text_edit = egui::TextEdit::singleline(&mut state.formula_text);
                    let edit_response = ui.put(edit_rect, text_edit);
                    edit_response.request_focus();

                    if edit_response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        pending_commit = Some((state.selected_cell, state.formula_text.clone()));
                        state.is_editing = false;
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        state.is_editing = false;
                        state.formula_text = sheet.input_text(state.selected_cell);
                    }
                } else {
                    let painter = ui.painter();
                    if is_selected {
                        painter.rect_filled(cell_rect, 0.0, tk.panel);
                        painter.rect_stroke(cell_rect, 0.0, Stroke::new(2.0, tk.accent), StrokeKind::Middle);
                    } else if is_header_row {
                        painter.rect_filled(cell_rect, 0.0, tk.panel_header);
                        if state.show_gridlines {
                            painter.rect_stroke(cell_rect, 0.0, Stroke::new(1.0, tk.border), StrokeKind::Middle);
                        }
                    } else {
                        if state.show_gridlines {
                            painter.rect_stroke(cell_rect, 0.0, Stroke::new(1.0, tk.border), StrokeKind::Middle);
                        }
                    }

                    let val = sheet.value(cell_ref);
                    let display_str = match val {
                        Value::Number(n) => format!("{n}"),
                        Value::Text(t) => t.to_string(),
                        Value::Bool(b) => {
                            if b {
                                "TRUE".into()
                            } else {
                                "FALSE".into()
                            }
                        }
                        Value::Error(err) => err.as_str().to_string(),
                        Value::Empty => String::new(),
                        _ => String::new(),
                    };

                    if !display_str.is_empty() {
                        let margin = vec2(4.0, 0.0);
                        let text_pos = pos2(cell_rect.min.x + margin.x, cell_rect.center().y);
                        let text_color = if is_header_row { tk.text_dim } else { tk.text };
                        let font_weight = egui::FontId::proportional(12.0);
                        painter.text(text_pos, Align2::LEFT_CENTER, display_str, font_weight, text_color);
                    }
                }
            }
        }

        // 2. Column Headers A..ZZ.. (with resize handles on right edges)
        for (c_idx, c) in (start_col..end_col).enumerate() {
            let x = col_x[c_idx];
            let cw = *state.col_widths.get(&c).unwrap_or(&default_col_w);
            let c_rect = Rect::from_min_size(pos2(x, origin.y), vec2(cw, header_h));
            if !view_rect.intersects(c_rect) {
                continue;
            }

            let col_name = col_to_name(c);
            let is_col_sel = state.selected_cell.col == c;
            let bg = if is_col_sel { tk.accent_soft } else { tk.panel_header };
            let painter = ui.painter();
            painter.rect_filled(c_rect, 0.0, bg);
            painter.rect_stroke(c_rect, 0.0, Stroke::new(1.0, tk.border), StrokeKind::Middle);
            if state.show_headings {
                painter.text(c_rect.center(), Align2::CENTER_CENTER, col_name, egui::FontId::proportional(12.0), tk.text);
            }

            // Column resize handle on the right edge
            let handle_rect = Rect::from_min_size(pos2(c_rect.right() - 3.0, c_rect.top()), vec2(6.0, c_rect.height()));
            let handle_resp = ui.interact(handle_rect, ui.scope_id().with(("col_resize", c)), Sense::drag());
            if handle_resp.hovered() || handle_resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if handle_resp.dragged() {
                let new_w = (cw + handle_resp.drag_delta().x).clamp(20.0, 600.0);
                state.col_widths.insert(c, new_w);
            }
        }

        // 3. Row Headers 1..100000.. (with resize handles on bottom edges)
        for (r_idx, r) in (start_row..end_row).enumerate() {
            let y = row_y[r_idx];
            let rh = *state.row_heights.get(&r).unwrap_or(&default_row_h);
            let r_rect = Rect::from_min_size(pos2(origin.x, y), vec2(header_w, rh));
            if !view_rect.intersects(r_rect) {
                continue;
            }

            let is_row_sel = state.selected_cell.row == r;
            let bg = if is_row_sel { tk.accent_soft } else { tk.panel_header };
            let painter = ui.painter();
            painter.rect_filled(r_rect, 0.0, bg);
            painter.rect_stroke(r_rect, 0.0, Stroke::new(1.0, tk.border), StrokeKind::Middle);
            if state.show_headings {
                painter.text(r_rect.center(), Align2::CENTER_CENTER, (r + 1).to_string(), egui::FontId::proportional(12.0), tk.text);
            }

            // Row resize handle on the bottom edge
            let handle_rect = Rect::from_min_size(pos2(r_rect.left(), r_rect.bottom() - 3.0), vec2(r_rect.width(), 6.0));
            let handle_resp = ui.interact(handle_rect, ui.scope_id().with(("row_resize", r)), Sense::drag());
            if handle_resp.hovered() || handle_resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
            if handle_resp.dragged() {
                let new_h = (rh + handle_resp.drag_delta().y).clamp(14.0, 300.0);
                state.row_heights.insert(r, new_h);
            }
        }

        // 4. Top-Left Header corner
        {
            let painter = ui.painter();
            let corner_rect = Rect::from_min_size(origin, vec2(header_w, header_h));
            painter.rect_filled(corner_rect, 0.0, tk.panel_header);
            painter.rect_stroke(corner_rect, 0.0, Stroke::new(1.0, tk.border), StrokeKind::Middle);
        }
    });

    if let Some((cell, text)) = pending_commit {
        set_cell_text(app, cell, &text);
        *value_changed = true;
    }
}
