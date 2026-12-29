//! 3D viewport overlay renderer for active simulation studies:
//! - Contour-shaded 3D surface triangles (`egui::Mesh` with per-vertex `jet_color`, back-to-front sorted)
//! - Solid yellow mesh with crisp black edges when hiding CAD bodies (FreeCAD-style FEM mesh view)
//! - Rich constraint glyphs (Fixed hatched ground plate, Pin/Roller, Rigid Body spider, Spring coil),
//!   directional load glyphs (Force arrow, distributed Pressure array, Gravity, Centrifugal ring),
//!   and Contact bonded-interface markers — each individually toggleable via the Browser eye icons
//! - **Draggable & vertically resizable** themed min/max contour legend window anchored left of the View Cube
//!   whose tick labels scale dynamically as the legend expands toward the bottom of the viewport

use egui::{Color32, Mesh, Pos2, Rect, Sense, Stroke, Vec2, epaint::Vertex};
use tanit_engine::doc::project_model::{EnvironmentDocumentData, EnvironmentKind};
use tanit_engine::doc::sim_study::{ConstraintKind, LoadKind, SimulationStudy};
use tanit_theme::Tokens;

use crate::SolveApp;

const DEFAULT_LEGEND_W: f32 = 136.0;
const DEFAULT_LEGEND_H: f32 = 228.0;
const MIN_LEGEND_W: f32 = 112.0;
const MIN_LEGEND_H: f32 = 140.0;
const MAX_LEGEND_W: f32 = 320.0;

/// Compute how many evenly spaced scalar tick labels fit cleanly inside a legend bar of height `bar_h`.
pub fn legend_tick_count(bar_h: f32) -> usize {
    ((bar_h / 42.0).round() as usize).clamp(3, 25)
}

/// Return the currently active [`SimulationStudy`], if any.
pub fn active_study(app: &SolveApp) -> Option<&SimulationStudy> {
    let doc_id = app
        .sim
        .active_doc_id
        .as_deref()
        .or_else(|| app.project.environment(EnvironmentKind::Sim).and_then(|e| e.documents.first()).map(|d| d.id.as_str()))?;
    let doc = app.project.document(doc_id)?;
    let EnvironmentDocumentData::Sim(sim_doc) = &doc.data else {
        return None;
    };
    sim_doc.active_study()
}

/// Paint the **draggable & resizable** contour legend window using TANIT theme tokens.
/// Defaults right next to the left side of the View Cube and can extend down to the viewport bottom.
pub fn paint_legend_bar(
    app: &mut SolveApp,
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    _dialog_rect: Option<Rect>,
    study: &SimulationStudy,
    active_field_name: Option<&str>,
) {
    let Some(results) = &study.results else {
        return;
    };
    let field = active_field_name
        .and_then(|name| results.fields.iter().find(|f| f.name == name))
        .or_else(|| results.fields.first());
    let Some(field) = field else {
        return;
    };

    let t = Tokens::get();
    let max_h = (rect.height() - 24.0).max(MIN_LEGEND_H);
    if app.sim.legend_size.x < MIN_LEGEND_W || app.sim.legend_size.y < MIN_LEGEND_H {
        app.sim.legend_size = Vec2::new(DEFAULT_LEGEND_W, DEFAULT_LEGEND_H);
    }
    let card_w = app.sim.legend_size.x.clamp(MIN_LEGEND_W, MAX_LEGEND_W);
    let card_h = app.sim.legend_size.y.clamp(MIN_LEGEND_H, max_h);

    // Default position: immediately to the left of the View Cube at the top of the viewport.
    let view_cube_reserve = 164.0;
    let right_edge = (rect.right() - view_cube_reserve).max(rect.left() + card_w + 12.0);
    let default_pos = Pos2::new(right_edge - card_w, rect.top() + 12.0);

    let mut pos = default_pos + app.sim.legend_offset;
    pos.x = pos.x.clamp(rect.left() + 6.0, (rect.right() - card_w - 6.0).max(rect.left() + 6.0));
    pos.y = pos.y.clamp(rect.top() + 6.0, (rect.bottom() - card_h - 6.0).max(rect.top() + 6.0));
    let box_rect = Rect::from_min_size(pos, Vec2::new(card_w, card_h));

    // Bottom edge + bottom-right corner resize handles so the legend smoothly extends to the bottom.
    let corner_grip = Rect::from_min_max(Pos2::new(box_rect.right() - 18.0, box_rect.bottom() - 18.0), box_rect.max);
    let bottom_grip = Rect::from_min_max(Pos2::new(box_rect.left() + 8.0, box_rect.bottom() - 10.0), Pos2::new(box_rect.right() - 18.0, box_rect.bottom()));

    let corner_resp = ui.interact(corner_grip, egui::Id::unique("sim_legend_resize_corner"), Sense::drag());
    let bottom_resp = ui.interact(bottom_grip, egui::Id::unique("sim_legend_resize_bottom"), Sense::drag());

    if corner_resp.hovered() || corner_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
    } else if bottom_resp.hovered() || bottom_resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if corner_resp.dragged() {
        let delta = corner_resp.drag_delta();
        app.sim.legend_size.x = (app.sim.legend_size.x + delta.x).clamp(MIN_LEGEND_W, MAX_LEGEND_W);
        app.sim.legend_size.y = (app.sim.legend_size.y + delta.y).clamp(MIN_LEGEND_H, max_h);
    } else if bottom_resp.dragged() {
        app.sim.legend_size.y = (app.sim.legend_size.y + bottom_resp.drag_delta().y).clamp(MIN_LEGEND_H, max_h);
    }

    // Drag anywhere else on the legend card to reposition it.
    let drag_resp = ui.interact(box_rect, egui::Id::unique("sim_legend_drag"), Sense::drag());
    let resizing = corner_resp.dragged() || bottom_resp.dragged();
    if drag_resp.dragged() && !resizing {
        app.sim.legend_offset += drag_resp.drag_delta();
    } else if drag_resp.hovered() && !corner_resp.hovered() && !bottom_resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }

    painter.rect_filled(box_rect, t.radius_md, t.panel.gamma_multiply(0.94));
    painter.rect_stroke(box_rect, t.radius_md, Stroke::new(1.0, t.border), egui::StrokeKind::Inside);

    let header_clip = painter.with_clip_rect(box_rect.shrink(4.0));
    header_clip.text(
        Pos2::new(box_rect.left() + 8.0, box_rect.top() + 13.0),
        egui::Align2::LEFT_CENTER,
        &field.name,
        egui::FontId::proportional(t.font_small),
        t.text,
    );

    let bar_w = (card_w * 0.13).clamp(12.0, 22.0);
    let grad_top = box_rect.top() + 28.0;
    let bar_h = (card_h - 56.0).max(48.0);
    let steps = ((bar_h / 5.0).round() as usize).clamp(28, 160);
    let step_h = bar_h / steps as f32;
    for i in 0..steps {
        let frac = 1.0 - (i as f32 / (steps.saturating_sub(1).max(1) as f32));
        let col = jet_color(frac);
        let r = Rect::from_min_size(Pos2::new(box_rect.left() + 10.0, grad_top + i as f32 * step_h), Vec2::new(bar_w, step_h + 0.6));
        painter.rect_filled(r, 0.0, col);
    }
    painter.rect_stroke(
        Rect::from_min_size(Pos2::new(box_rect.left() + 10.0, grad_top), Vec2::new(bar_w, bar_h)),
        1.0,
        Stroke::new(0.8, t.border),
        egui::StrokeKind::Outside,
    );

    // Dynamic tick labels scaled to `bar_h`.
    let label_x = box_rect.left() + 18.0 + bar_w;
    let tick_count = legend_tick_count(bar_h);
    let tick_stroke = Stroke::new(1.0, t.text_dim.gamma_multiply(0.8));
    for i in 0..tick_count {
        let frac = 1.0 - (i as f32 / (tick_count.saturating_sub(1).max(1) as f32));
        let val = field.min_val + (field.max_val - field.min_val) * f64::from(frac);
        let y = grad_top + (1.0 - frac) * bar_h;
        let col = if i == 0 || i == tick_count - 1 { t.text } else { t.text_dim };
        painter.line_segment([Pos2::new(box_rect.left() + 10.0 + bar_w, y), Pos2::new(box_rect.left() + 14.0 + bar_w, y)], tick_stroke);
        header_clip.text(
            Pos2::new(label_x, y.clamp(grad_top + 5.0, grad_top + bar_h - 5.0)),
            egui::Align2::LEFT_CENTER,
            format!("{val:.2} {}", field.unit),
            egui::FontId::proportional(t.font_small),
            col,
        );
    }

    let source_label = if results.solver_name.is_empty() { "Preview" } else { results.solver_name.as_str() };
    header_clip.text(
        Pos2::new(box_rect.left() + 8.0, box_rect.bottom() - 12.0),
        egui::Align2::LEFT_CENTER,
        source_label,
        egui::FontId::proportional((t.font_small - 1.0).max(9.0)),
        t.text_dim,
    );

    // Bottom-right diagonal resize grip lines.
    let grip_stroke = Stroke::new(1.0, t.text_dim.gamma_multiply(0.7));
    for offset in [4.0_f32, 8.0_f32, 12.0_f32] {
        painter.line_segment(
            [Pos2::new(box_rect.right() - offset, box_rect.bottom() - 2.0), Pos2::new(box_rect.right() - 2.0, box_rect.bottom() - offset)],
            grip_stroke,
        );
    }
}

/// Perceptually legible blue -> cyan -> green -> yellow -> red contour ramp.
pub fn jet_color(t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let r = (1.5 - (4.0 * t - 3.0).abs()).clamp(0.0, 1.0);
    let g = (1.5 - (4.0 * t - 2.0).abs()).clamp(0.0, 1.0);
    let b = (1.5 - (4.0 * t - 1.0).abs()).clamp(0.0, 1.0);
    Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

/// Shade the FreeCAD-style golden-yellow mesh face with opaque Blinn-Phong lighting
/// (ambient + Lambertian diffuse + specular highlight) for crisp solid depth and reflection.
fn shade_yellow_face(a: [f64; 3], b: [f64; 3], c: [f64; 3], eye: [f64; 3]) -> Color32 {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let nx = ab[1] * ac[2] - ab[2] * ac[1];
    let ny = ab[2] * ac[0] - ab[0] * ac[2];
    let nz = ab[0] * ac[1] - ab[1] * ac[0];
    let nlen = (nx * nx + ny * ny + nz * nz).sqrt();
    let (mut nx, mut ny, mut nz) = if nlen > 1e-9 { (nx / nlen, ny / nlen, nz / nlen) } else { (0.0, 0.0, 1.0) };

    let cx = (a[0] + b[0] + c[0]) / 3.0;
    let cy = (a[1] + b[1] + c[1]) / 3.0;
    let cz = (a[2] + b[2] + c[2]) / 3.0;
    let vx = eye[0] - cx;
    let vy = eye[1] - cy;
    let vz = eye[2] - cz;
    let vlen = (vx * vx + vy * vy + vz * vz).sqrt();
    let (vx, vy, vz) = if vlen > 1e-9 { (vx / vlen, vy / vlen, vz / vlen) } else { (0.0, 0.0, 1.0) };

    // Ensure normal faces the camera (for interior cylinder walls as well as exterior faces).
    if nx * vx + ny * vy + nz * vz < 0.0 {
        nx = -nx;
        ny = -ny;
        nz = -nz;
    }

    // Headlamp-offset key light so every face reads solidly with a bright metallic sheen on curved walls.
    let lx = (vx + 0.25).clamp(-2.0, 2.0);
    let ly = (vy - 0.18).clamp(-2.0, 2.0);
    let lz = (vz + 0.42).clamp(-2.0, 2.0);
    let llen = (lx * lx + ly * ly + lz * lz).sqrt().max(1e-9);
    let (lx, ly, lz) = (lx / llen, ly / llen, lz / llen);

    let ndotl = (nx * lx + ny * ly + nz * lz).max(0.0);
    let hx = lx + vx;
    let hy = ly + vy;
    let hz = lz + vz;
    let hlen = (hx * hx + hy * hy + hz * hz).sqrt().max(1e-9);
    let ndoth = (nx * (hx / hlen) + ny * (hy / hlen) + nz * (hz / hlen)).max(0.0);
    let spec = ndoth.powf(26.0) * 0.58;

    let diffuse = 0.28 + 0.68 * ndotl;
    let r = (224.0 * diffuse + 255.0 * spec).clamp(0.0, 255.0) as u8;
    let g = (168.0 * diffuse + 232.0 * spec).clamp(0.0, 255.0) as u8;
    let bl = (14.0 * diffuse + 140.0 * spec).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(r, g, bl)
}

fn draw_dashed_line(painter: &egui::Painter, a: Pos2, b: Pos2, dash: f32, gap: f32, stroke: Stroke) {
    let v = b - a;
    let total = v.length();
    if total <= 1.0 {
        return;
    }
    let dir = v / total;
    let mut d = 0.0;
    while d < total {
        let end = (d + dash).min(total);
        painter.line_segment([a + dir * d, a + dir * end], stroke);
        d += dash + gap;
    }
}

fn shade_color(base: Color32, factor: f32) -> Color32 {
    let r = (f32::from(base.r()) * factor).clamp(0.0, 255.0) as u8;
    let g = (f32::from(base.g()) * factor).clamp(0.0, 255.0) as u8;
    let b = (f32::from(base.b()) * factor).clamp(0.0, 255.0) as u8;
    Color32::from_rgba_unmultiplied(r, g, b, base.a())
}

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-5 { [v[0] / len, v[1] / len, v[2] / len] } else { [0.0, 0.0, 1.0] }
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn basis_for_normal(n: [f32; 3]) -> ([f32; 3], [f32; 3], [f32; 3]) {
    let w = norm3(n);
    let ref_up = if w[2].abs() < 0.85 { [0.0_f32, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let u = norm3(cross3(ref_up, w));
    let v = norm3(cross3(w, u));
    (u, v, w)
}

/// Draw a 3D shaded rectangular clamp block flush on a surface point `origin` aligned to `normal`.
fn draw_3d_constraint_block(
    painter: &egui::Painter,
    origin: [f32; 3],
    normal: [f32; 3],
    half_w: f32,
    half_h: f32,
    depth: f32,
    base_color: Color32,
    project: &impl Fn([f32; 3]) -> Option<(Pos2, f32)>,
) {
    let (u, v, w) = basis_for_normal(normal);
    let pt = |su: f32, sv: f32, sw: f32| -> [f32; 3] {
        [
            origin[0] + u[0] * su + v[0] * sv + w[0] * sw,
            origin[1] + u[1] * su + v[1] * sv + w[1] * sw,
            origin[2] + u[2] * su + v[2] * sv + w[2] * sw,
        ]
    };
    let corners_3d = [
        pt(-half_w, -half_h, 0.0),
        pt(half_w, -half_h, 0.0),
        pt(half_w, half_h, 0.0),
        pt(-half_w, half_h, 0.0),
        pt(-half_w, -half_h, depth),
        pt(half_w, -half_h, depth),
        pt(half_w, half_h, depth),
        pt(-half_w, half_h, depth),
    ];
    let mut c2 = [Pos2::ZERO; 8];
    let mut cz = [0.0_f32; 8];
    for i in 0..8 {
        let Some((p, z)) = project(corners_3d[i]) else { return };
        c2[i] = p;
        cz[i] = z;
    }
    let faces: [([usize; 4], f32); 6] = [
        ([0, 1, 2, 3], 0.58), // back / flush on body
        ([4, 5, 6, 7], 1.12), // front face
        ([0, 1, 5, 4], 0.72), // bottom
        ([2, 3, 7, 6], 0.96), // top
        ([1, 2, 6, 5], 0.84), // right
        ([3, 0, 4, 7], 0.66), // left
    ];
    let mut order: Vec<(f32, [usize; 4], f32)> = faces
        .into_iter()
        .map(|(idx, shade)| ((cz[idx[0]] + cz[idx[1]] + cz[idx[2]] + cz[idx[3]]) * 0.25, idx, shade))
        .collect();
    order.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let outline = Stroke::new(0.9, shade_color(base_color, 0.42));
    for (_, idx, shade) in order {
        let poly = vec![c2[idx[0]], c2[idx[1]], c2[idx[2]], c2[idx[3]]];
        painter.add(egui::Shape::convex_polygon(poly, shade_color(base_color, shade), outline));
    }
}

/// Draw a 3D shaded solid arrow pointing along `dir` with its tip anchored at `tip`.
fn draw_3d_arrow(
    painter: &egui::Painter,
    tip: [f32; 3],
    dir: [f32; 3],
    shaft_len: f32,
    head_len: f32,
    shaft_r: f32,
    head_r: f32,
    base_color: Color32,
    project: &impl Fn([f32; 3]) -> Option<(Pos2, f32)>,
) {
    let d = norm3(dir);
    let tail = [tip[0] - d[0] * (shaft_len + head_len), tip[1] - d[1] * (shaft_len + head_len), tip[2] - d[2] * (shaft_len + head_len)];
    let neck = [tip[0] - d[0] * head_len, tip[1] - d[1] * head_len, tip[2] - d[2] * head_len];
    let (Some((p_tail, _)), Some((p_neck, _)), Some((p_tip, _))) = (project(tail), project(neck), project(tip)) else {
        return;
    };
    let screen_vec = p_tip - p_tail;
    let screen_len = screen_vec.length();
    if screen_len < 3.0 {
        return;
    }
    let su = screen_vec / screen_len;
    let sn = Vec2::new(-su.y, su.x);

    // Thick 3D-shaded rectangular shaft (two longitudinal tones for round cylinder look).
    let hw_s = shaft_r.max(1.8);
    let shaft_light = vec![p_tail, p_neck, p_neck + sn * hw_s, p_tail + sn * hw_s];
    let shaft_dark = vec![p_tail - sn * hw_s, p_neck - sn * hw_s, p_neck, p_tail];
    let edge = Stroke::new(0.7, shade_color(base_color, 0.42));
    painter.add(egui::Shape::convex_polygon(shaft_light, shade_color(base_color, 1.12), Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(shaft_dark, shade_color(base_color, 0.72), Stroke::NONE));
    painter.line_segment([p_tail + sn * hw_s, p_neck + sn * hw_s], edge);
    painter.line_segment([p_tail - sn * hw_s, p_neck - sn * hw_s], edge);
    painter.line_segment([p_tail - sn * hw_s, p_tail + sn * hw_s], edge);

    // 3D-shaded faceted cone/pyramid arrowhead.
    let hw_h = head_r.max(4.8);
    let head_light = vec![p_tip, p_neck, p_neck + sn * hw_h];
    let head_dark = vec![p_tip, p_neck - sn * hw_h, p_neck];
    painter.add(egui::Shape::convex_polygon(head_light, shade_color(base_color, 1.18), Stroke::NONE));
    painter.add(egui::Shape::convex_polygon(head_dark, shade_color(base_color, 0.66), Stroke::NONE));
    painter.line_segment([p_tip, p_neck + sn * hw_h], edge);
    painter.line_segment([p_tip, p_neck - sn * hw_h], edge);
    painter.line_segment([p_neck - sn * hw_h, p_neck + sn * hw_h], edge);
}

fn draw_constraint_glyphs(
    painter: &egui::Painter,
    kind: ConstraintKind,
    samples: &[([f32; 3], [f32; 3])],
    label: &str,
    color: Color32,
    scale: f32,
    project: &impl Fn([f32; 3]) -> Option<(Pos2, f32)>,
) {
    let block_w = (scale * 0.042).clamp(2.2, 7.5);
    let block_h = (scale * 0.056).clamp(3.0, 10.0);
    let block_d = (scale * 0.022).clamp(1.2, 4.0);
    for &(pos, normal) in samples {
        match kind {
            ConstraintKind::Fixed => {
                draw_3d_constraint_block(painter, pos, normal, block_w, block_h, block_d, color, project);
            }
            ConstraintKind::RigidBody => {
                if let Some((p, _)) = project(pos) {
                    let r = 8.0;
                    let diamond = vec![Pos2::new(p.x, p.y - r), Pos2::new(p.x + r, p.y), Pos2::new(p.x, p.y + r), Pos2::new(p.x - r, p.y)];
                    painter.add(egui::Shape::convex_polygon(diamond, shade_color(color, 0.92), Stroke::new(1.2, shade_color(color, 0.45))));
                    let dash_stroke = Stroke::new(1.2, color);
                    for (ox, oy) in [(-18.0, -10.0), (18.0, -10.0), (-18.0, 10.0), (18.0, 10.0)] {
                        let target = Pos2::new(p.x + ox, p.y + oy);
                        draw_dashed_line(painter, p, target, 4.0, 3.0, dash_stroke);
                        painter.circle_filled(target, 2.5, color);
                    }
                }
            }
            ConstraintKind::Spring => {
                if let Some((p, _)) = project(pos) {
                    let stroke = Stroke::new(1.8, color);
                    let mut prev = p;
                    for i in 1..=6 {
                        let ox = if i % 2 == 0 { -6.0 } else { 6.0 };
                        let next = Pos2::new(p.x + ox, p.y + (i as f32) * 3.5);
                        painter.line_segment([prev, next], stroke);
                        prev = next;
                    }
                    let base_y = p.y + 21.0;
                    painter.line_segment([Pos2::new(p.x - 10.0, base_y), Pos2::new(p.x + 10.0, base_y)], Stroke::new(2.2, color));
                }
            }
            ConstraintKind::Pin | ConstraintKind::Roller | ConstraintKind::Displacement => {
                draw_3d_constraint_block(painter, pos, normal, block_w * 0.85, block_h * 0.85, block_d * 0.85, color, project);
                if let Some((p, _)) = project(pos) {
                    painter.circle_stroke(Pos2::new(p.x - 4.0, p.y + 9.0), 3.0, Stroke::new(1.4, color));
                    painter.circle_stroke(Pos2::new(p.x + 4.0, p.y + 9.0), 3.0, Stroke::new(1.4, color));
                }
            }
            _ => {
                if let Some((p, _)) = project(pos) {
                    painter.circle_filled(p, 5.5, color);
                    painter.circle_stroke(p, 8.0, Stroke::new(1.4, shade_color(color, 0.45)));
                }
            }
        }
    }
    if let Some(&(first, _)) = samples.first()
        && let Some((p, _)) = project(first)
    {
        painter.text(Pos2::new(p.x, p.y + 18.0), egui::Align2::CENTER_TOP, label, egui::FontId::proportional(10.0), color);
    }
}

fn draw_load_glyphs(
    painter: &egui::Painter,
    kind: LoadKind,
    samples: &[([f32; 3], [f32; 3])],
    dir: [f32; 3],
    label: &str,
    color: Color32,
    scale: f32,
    project: &impl Fn([f32; 3]) -> Option<(Pos2, f32)>,
) {
    let shaft_len = (scale * 0.14).clamp(6.0, 24.0);
    let head_len = (scale * 0.08).clamp(3.5, 13.0);
    for &(pos, _) in samples {
        match kind {
            LoadKind::Centrifugal => {
                if let Some((p, _)) = project(pos) {
                    painter.circle_stroke(p, 16.0, Stroke::new(2.0, color));
                    draw_arrow_2d(painter, Pos2::new(p.x + 16.0, p.y - 4.0), Pos2::new(p.x + 16.0, p.y + 4.0), color, 2.0, 7.5);
                }
            }
            _ => {
                draw_3d_arrow(painter, pos, dir, shaft_len, head_len, 2.3, 5.6, color, project);
            }
        }
    }
    if let Some(&(first, _)) = samples.first() {
        let d = norm3(dir);
        let tail = [
            first[0] - d[0] * (shaft_len + head_len + 3.0),
            first[1] - d[1] * (shaft_len + head_len + 3.0),
            first[2] - d[2] * (shaft_len + head_len + 3.0),
        ];
        if let Some((p_tail, _)) = project(tail) {
            painter.text(Pos2::new(p_tail.x, p_tail.y - 6.0), egui::Align2::CENTER_BOTTOM, label, egui::FontId::proportional(10.5), color);
        }
    }
}

fn study_scale(study: &SimulationStudy) -> f32 {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for b in study.cad_links.iter().filter_map(|l| l.bounds) {
        min[0] = min[0].min(b[0]);
        min[1] = min[1].min(b[1]);
        min[2] = min[2].min(b[2]);
        max[0] = max[0].max(b[3]);
        max[1] = max[1].max(b[4]);
        max[2] = max[2].max(b[5]);
    }
    if min[0].is_finite() && max[0].is_finite() {
        let dx = max[0] - min[0];
        let dy = max[1] - min[1];
        let dz = max[2] - min[2];
        ((dx * dx + dy * dy + dz * dz).sqrt() as f32).max(20.0)
    } else {
        100.0
    }
}

fn draw_arrow_2d(painter: &egui::Painter, tail: Pos2, tip: Pos2, color: Color32, width: f32, head_len: f32) {
    painter.line_segment([tail, tip], Stroke::new(width, color));
    let v = tip - tail;
    let len = v.length();
    if len > 2.0 {
        let u = v / len;
        let n = Vec2::new(-u.y, u.x);
        let hw = head_len * 0.48;
        let head = vec![tip, tip - u * head_len + n * hw, tip - u * head_len - n * hw];
        painter.add(egui::Shape::convex_polygon(head, color, Stroke::NONE));
    }
}

/// Render active study contour faces, solid yellow mesh (when body hidden), wireframe, upgraded BC/load/contact glyphs, and legend.
pub fn paint_sim_overlay(
    app: &mut SolveApp,
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    viewport_rect: Rect,
    eye: [f64; 3],
    project: impl Fn([f32; 3]) -> Option<(Pos2, f32)>,
) {
    let Some(study) = active_study(app).cloned() else {
        return;
    };
    let t = Tokens::get();
    let any_body_hidden = !study.cad_links.is_empty() && study.cad_links.iter().any(|l| !app.session.body_visible(&l.body_name));
    let show_solid_yellow = app.sim.show_mesh_wireframe && (any_body_hidden || app.sim.solid_mesh_display);

    if let Some(mesh) = &study.mesh_data {
        let contour_values = if app.sim.show_results_contour {
            study.results.as_ref().and_then(|r| {
                app.sim
                    .active_result_field
                    .as_deref()
                    .and_then(|name| r.fields.iter().find(|f| f.name == name))
                    .or_else(|| r.fields.first())
                    .map(|f| f.normalized_values.as_slice())
            })
        } else {
            None
        };

        let draw_solid_mesh = (contour_values.is_some() || show_solid_yellow) && !mesh.nodes.is_empty() && !mesh.surface_tris.is_empty();

        // 1. Opaque, backface-culled, depth-sorted triangles drawn WITH their own black edges so
        //    closer solid faces completely occlude farther faces and wireframe lines (zero bleed-through).
        if draw_solid_mesh {
            let mut sorted: Vec<(f32, [Pos2; 3], [Color32; 3])> = Vec::with_capacity(mesh.surface_tris.len());
            for &[a, b, c] in &mesh.surface_tris {
                let (Some(&na), Some(&nb), Some(&nc)) = (mesh.nodes.get(a), mesh.nodes.get(b), mesh.nodes.get(c)) else {
                    continue;
                };
                let (Some((pa, za)), Some((pb, zb)), Some((pc, zc))) = (
                    project([na[0] as f32, na[1] as f32, na[2] as f32]),
                    project([nb[0] as f32, nb[1] as f32, nb[2] as f32]),
                    project([nc[0] as f32, nc[1] as f32, nc[2] as f32]),
                ) else {
                    continue;
                };
                // Screen-space backface culling (egui Y-down: CCW outward triangles have signed area < 0).
                let signed_area = (pb.x - pa.x) * (pc.y - pa.y) - (pb.y - pa.y) * (pc.x - pa.x);
                if signed_area >= 0.0 {
                    continue;
                }
                let cols = if let Some(vals) = contour_values
                    && !vals.is_empty()
                {
                    let ca = jet_color(vals[a % vals.len()]);
                    let cb = jet_color(vals[b % vals.len()]);
                    let cc = jet_color(vals[c % vals.len()]);
                    [ca, cb, cc]
                } else {
                    let ycol = shade_yellow_face(na, nb, nc, eye);
                    [ycol, ycol, ycol]
                };
                sorted.push(((za + zb + zc) / 3.0, [pa, pb, pc], cols));
            }
            sorted.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));

            let edge_stroke = if contour_values.is_some() {
                Stroke::new(0.65, Color32::from_rgba_unmultiplied(15, 18, 22, 130))
            } else {
                Stroke::new(0.85, Color32::BLACK)
            };
            let draw_edges = app.sim.show_mesh_wireframe;
            for (_, pts, cols) in sorted {
                let mut tri_mesh = Mesh::default();
                for k in 0..3 {
                    tri_mesh.vertices.push(Vertex { pos: pts[k], uv: Pos2::ZERO, color: cols[k] });
                }
                tri_mesh.indices.extend_from_slice(&[0, 1, 2]);
                painter.add(egui::Shape::mesh(tri_mesh));
                if draw_edges {
                    painter.line_segment([pts[0], pts[1]], edge_stroke);
                    painter.line_segment([pts[1], pts[2]], edge_stroke);
                    painter.line_segment([pts[2], pts[0]], edge_stroke);
                }
            }
        } else if app.sim.show_mesh_wireframe {
            // Wireframe-only preview over a visible CAD body.
            let stroke = Stroke::new(0.9, t.mesh_accent.gamma_multiply(0.82));
            for seg in &mesh.wireframe_segments {
                if let (Some((p0, _)), Some((p1, _))) = (project([seg[0], seg[1], seg[2]]), project([seg[3], seg[4], seg[5]])) {
                    painter.line_segment([p0, p1], stroke);
                }
            }
        }
    }

    let scale = study_scale(&study);
    let constraint_color = t.error; // Red for constraints
    let load_color = t.agent_ok; // Green for loads

    // 3. Constraints — distributed 3D RED clamp blocks/symbols (toggleable via Browser eye icon).
    if app.sim.show_constraints {
        for bc in &study.constraints {
            let mut samples: Vec<([f32; 3], [f32; 3])> = Vec::new();
            if !bc.refs.is_empty() {
                for r in &bc.refs {
                    if r.samples.is_empty() {
                        samples.push((r.point, r.normal));
                    } else {
                        for &p in &r.samples {
                            samples.push((p, r.normal));
                        }
                    }
                }
            } else if let Some(pos) = bc.glyph_pos {
                let n = bc.glyph_normal.unwrap_or([0.0, 0.0, -1.0]);
                samples.push((pos, n));
            }
            if !samples.is_empty() {
                draw_constraint_glyphs(painter, bc.kind, &samples, &bc.name, constraint_color, scale, &project);
            }
        }

        // Live preview while the Constraint task panel is open.
        if app.sim.open_panel == Some(crate::sim::panels::SimTaskPanel::Constraint)
            && !app.sim.constraint_draft.refs.is_empty()
        {
            let mut samples = Vec::new();
            for r in &app.sim.constraint_draft.refs {
                if r.samples.is_empty() {
                    samples.push((r.point, r.normal));
                } else {
                    for &p in &r.samples {
                        samples.push((p, r.normal));
                    }
                }
            }
            draw_constraint_glyphs(
                painter,
                app.sim.constraint_draft.kind,
                &samples,
                &app.sim.constraint_draft.name,
                constraint_color.gamma_multiply(0.85),
                scale,
                &project,
            );
        }
    }

    // 4. Loads — distributed 3D GREEN arrows (toggleable via Browser eye icon).
    if app.sim.show_loads {
        for load in &study.loads {
            let dir = norm3(load.direction);
            let mut samples: Vec<([f32; 3], [f32; 3])> = Vec::new();
            if !load.refs.is_empty() {
                for r in &load.refs {
                    if r.samples.is_empty() {
                        samples.push((r.point, r.normal));
                    } else {
                        for &p in &r.samples {
                            samples.push((p, r.normal));
                        }
                    }
                }
            } else if let Some(pos) = load.glyph_pos {
                samples.push((pos, dir));
            }
            if !samples.is_empty() {
                let label = format!("{:.0} {}", load.magnitude, load.unit);
                draw_load_glyphs(painter, load.kind, &samples, dir, &label, load_color, scale, &project);
            }
        }

        // Live preview while the Load task panel is open.
        if app.sim.open_panel == Some(crate::sim::panels::SimTaskPanel::Load)
            && !app.sim.load_draft.refs.is_empty()
        {
            let mut samples = Vec::new();
            for r in &app.sim.load_draft.refs {
                if r.samples.is_empty() {
                    samples.push((r.point, r.normal));
                } else {
                    for &p in &r.samples {
                        samples.push((p, r.normal));
                    }
                }
            }
            let dir = app.sim.load_draft.resolved_direction();
            let label = format!("{:.0} {}", app.sim.load_draft.magnitude, app.sim.load_draft.unit);
            draw_load_glyphs(
                painter,
                app.sim.load_draft.kind,
                &samples,
                dir,
                &label,
                load_color.gamma_multiply(0.85),
                scale,
                &project,
            );
        }
    }

    // 5. Contacts (independently toggleable via Browser eye icon).
    if app.sim.show_contacts && !study.contacts.is_empty() {
        let link_bounds: Vec<(&str, [f64; 6])> = study.cad_links.iter().filter_map(|l| l.bounds.map(|b| (l.body_id.as_str(), b))).collect();
        let center_of = |id: &str| -> Option<[f32; 3]> {
            let (_, b) = link_bounds.iter().find(|(bid, _)| *bid == id)?;
            Some([((b[0] + b[3]) * 0.5) as f32, ((b[1] + b[4]) * 0.5) as f32, ((b[2] + b[5]) * 0.5) as f32])
        };
        let contact_stroke = Stroke::new(1.8, t.warning);
        for pair in &study.contacts {
            if let (Some(c0), Some(c1)) = (center_of(&pair.master_body_id), center_of(&pair.slave_body_id))
                && let (Some((p0, _)), Some((p1, _))) = (project(c0), project(c1))
            {
                draw_dashed_line(painter, p0, p1, 6.0, 4.0, contact_stroke);
                let mid = Pos2::new(0.5 * (p0.x + p1.x), 0.5 * (p0.y + p1.y));
                let r = 6.0;
                let diamond = vec![
                    Pos2::new(mid.x, mid.y - r),
                    Pos2::new(mid.x + r, mid.y),
                    Pos2::new(mid.x, mid.y + r),
                    Pos2::new(mid.x - r, mid.y),
                ];
                painter.add(egui::Shape::convex_polygon(diamond, t.warning, Stroke::new(1.2, t.on_accent)));
                painter.text(Pos2::new(mid.x, mid.y - 10.0), egui::Align2::CENTER_BOTTOM, &pair.contact_type, egui::FontId::proportional(10.0), t.warning);
            }
        }
    }

    // 6. Draggable & vertically resizable contour legend window beside the View Cube.
    if app.sim.show_results_contour {
        let field_name = app.sim.active_result_field.clone();
        paint_legend_bar(app, ui, painter, viewport_rect, app.viewport.dialog_rect, &study, field_name.as_deref());
    }
}
