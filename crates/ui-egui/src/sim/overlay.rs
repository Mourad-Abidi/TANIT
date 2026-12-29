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

    // 3. Constraints (independently toggleable via Browser eye icon).
    if app.sim.show_constraints {
        for bc in &study.constraints {
            let Some(pos) = bc.glyph_pos else { continue };
            let Some((p, _)) = project(pos) else { continue };
            match bc.kind {
                ConstraintKind::Fixed => {
                    let h = 11.0;
                    let w = 10.0;
                    let tri = vec![p, Pos2::new(p.x - w, p.y + h), Pos2::new(p.x + w, p.y + h)];
                    painter.add(egui::Shape::convex_polygon(tri, t.agent_ok.gamma_multiply(0.85), Stroke::new(1.4, t.on_accent)));
                    let base_y = p.y + h;
                    painter.line_segment([Pos2::new(p.x - w - 5.0, base_y), Pos2::new(p.x + w + 5.0, base_y)], Stroke::new(2.0, t.agent_ok));
                    // Ground hatch ticks.
                    for dx in [-10.0_f32, -5.0, 0.0, 5.0, 10.0] {
                        painter.line_segment(
                            [Pos2::new(p.x + dx, base_y), Pos2::new(p.x + dx - 4.0, base_y + 6.0)],
                            Stroke::new(1.3, t.agent_ok),
                        );
                    }
                    painter.text(Pos2::new(p.x, base_y + 13.0), egui::Align2::CENTER_TOP, "Fixed", egui::FontId::proportional(10.0), t.agent_ok);
                }
                ConstraintKind::RigidBody => {
                    let r = 8.0;
                    let diamond = vec![
                        Pos2::new(p.x, p.y - r),
                        Pos2::new(p.x + r, p.y),
                        Pos2::new(p.x, p.y + r),
                        Pos2::new(p.x - r, p.y),
                    ];
                    painter.add(egui::Shape::convex_polygon(diamond, t.accent.gamma_multiply(0.82), Stroke::new(1.4, t.on_accent)));
                    let dash_stroke = Stroke::new(1.2, t.accent);
                    for (ox, oy) in [(-24.0, -14.0), (24.0, -14.0), (-24.0, 14.0), (24.0, 14.0)] {
                        let target = Pos2::new(p.x + ox, p.y + oy);
                        draw_dashed_line(painter, p, target, 4.0, 3.0, dash_stroke);
                        painter.circle_filled(target, 2.5, t.accent);
                    }
                    painter.text(Pos2::new(p.x, p.y + 18.0), egui::Align2::CENTER_TOP, "RBE", egui::FontId::proportional(10.0), t.accent);
                }
                ConstraintKind::Spring => {
                    let stroke = Stroke::new(1.7, t.agent_ok);
                    let mut prev = p;
                    for i in 1..=6 {
                        let ox = if i % 2 == 0 { -6.0 } else { 6.0 };
                        let next = Pos2::new(p.x + ox, p.y + (i as f32) * 3.5);
                        painter.line_segment([prev, next], stroke);
                        prev = next;
                    }
                    let base_y = p.y + 21.0;
                    painter.line_segment([Pos2::new(p.x - 10.0, base_y), Pos2::new(p.x + 10.0, base_y)], Stroke::new(2.0, t.agent_ok));
                    painter.text(Pos2::new(p.x, base_y + 4.0), egui::Align2::CENTER_TOP, "Spring", egui::FontId::proportional(10.0), t.agent_ok);
                }
                ConstraintKind::Pin | ConstraintKind::Roller | ConstraintKind::Displacement => {
                    let h = 10.0;
                    let w = 9.0;
                    let tri = vec![p, Pos2::new(p.x - w, p.y + h), Pos2::new(p.x + w, p.y + h)];
                    painter.add(egui::Shape::convex_polygon(tri, t.agent_ok.gamma_multiply(0.75), Stroke::new(1.4, t.on_accent)));
                    painter.circle_stroke(Pos2::new(p.x - 4.5, p.y + h + 3.5), 3.0, Stroke::new(1.3, t.agent_ok));
                    painter.circle_stroke(Pos2::new(p.x + 4.5, p.y + h + 3.5), 3.0, Stroke::new(1.3, t.agent_ok));
                    painter.text(Pos2::new(p.x, p.y + h + 9.0), egui::Align2::CENTER_TOP, bc.kind.label(), egui::FontId::proportional(10.0), t.agent_ok);
                }
                _ => {
                    painter.circle_filled(p, 5.5, t.agent_ok);
                    painter.circle_stroke(p, 8.0, Stroke::new(1.5, t.on_accent));
                }
            }
        }
    }

    // 4. Loads (independently toggleable via Browser eye icon).
    if app.sim.show_loads {
        for (idx, load) in study.loads.iter().enumerate() {
            let Some(pos) = load.glyph_pos else { continue };
            let dlen = (load.direction[0] * load.direction[0] + load.direction[1] * load.direction[1] + load.direction[2] * load.direction[2]).sqrt();
            let dir = if dlen > 1e-4 {
                [load.direction[0] / dlen, load.direction[1] / dlen, load.direction[2] / dlen]
            } else {
                [0.0, 0.0, -1.0]
            };
            let arrow_color = match load.kind {
                LoadKind::Gravity => t.warning,
                LoadKind::Pressure => t.accent,
                _ => t.error,
            };
            match load.kind {
                LoadKind::Pressure => {
                    // Distributed array of 5 perpendicular pressure arrows.
                    for ox in [-18.0_f32, -9.0, 0.0, 9.0, 18.0] {
                        let tip = [pos[0] + ox * 0.7, pos[1], pos[2]];
                        let tail = [tip[0] - dir[0] * 20.0, tip[1] - dir[1] * 20.0, tip[2] - dir[2] * 20.0];
                        if let (Some((p_tail, _)), Some((p_tip, _))) = (project(tail), project(tip)) {
                            draw_arrow_2d(painter, p_tail, p_tip, arrow_color, 1.8, 7.5);
                        }
                    }
                    if let Some((p_tip, _)) = project(pos) {
                        painter.text(
                            Pos2::new(p_tip.x, p_tip.y - 28.0),
                            egui::Align2::CENTER_BOTTOM,
                            format!("{:.1} {}", load.magnitude, load.unit),
                            egui::FontId::proportional(10.5),
                            arrow_color,
                        );
                    }
                }
                LoadKind::Centrifugal => {
                    if let Some((p, _)) = project(pos) {
                        painter.circle_stroke(p, 16.0, Stroke::new(1.8, arrow_color));
                        draw_arrow_2d(painter, Pos2::new(p.x + 16.0, p.y - 4.0), Pos2::new(p.x + 16.0, p.y + 4.0), arrow_color, 1.8, 7.0);
                        painter.text(
                            Pos2::new(p.x, p.y - 21.0),
                            egui::Align2::CENTER_BOTTOM,
                            format!("{:.0} {}", load.magnitude, load.unit),
                            egui::FontId::proportional(10.5),
                            arrow_color,
                        );
                    }
                }
                _ => {
                    let spread = (idx as f32 - 0.0) * 0.0;
                    let tail = [pos[0] - dir[0] * 30.0 + spread, pos[1] - dir[1] * 30.0, pos[2] - dir[2] * 30.0];
                    if let (Some((p_tail, _)), Some((p_tip, _))) = (project(tail), project(pos)) {
                        draw_arrow_2d(painter, p_tail, p_tip, arrow_color, 2.8, 11.0);
                        painter.text(
                            Pos2::new(p_tail.x + 6.0, p_tail.y - 2.0),
                            egui::Align2::LEFT_CENTER,
                            format!("{:.0} {}", load.magnitude, load.unit),
                            egui::FontId::proportional(10.5),
                            arrow_color,
                        );
                    }
                }
            }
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
