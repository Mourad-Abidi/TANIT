//! Modular 3D Garage Scene Mode controller for TANIT.
//!
//! - The CAD solid **never moves**: instead, the garage smoothly transforms around the solid
//!   so the chosen support surface (green cutting mat or large-part floor zone) always sits
//!   flush beneath `model_bounds.min.z` — guaranteeing the solid never sinks under the table or floor.
//! - Smooth continuous fade transition (`0.0..=1.0`) when toggling between Normal Mode and Garage Mode.
//! - Starting a sketch / empty model automatically begins on the **green cutting mat**; when the
//!   model/sketch dimensions exceed the workbench mat, the garage smoothly slides to place it in
//!   the **Large Part Zone** on the floor.
//! - Manual 3D gizmo (`Triad`) translates/rotates the garage offset relative to the stationary solid.

use crate::SolveApp;
use crate::gizmo::{Change, Triad};
use cad_values::Vec3;
use tanit_viewport::Camera;
use tanit_viewport::vec::Bounds;
use tanit_viewport_gpu::garage::{
    GarageConfig, GarageQuality, PlacementResult, PlacementZone, compute_placement, confine_camera_in_garage, transformed_room_bounds,
};

const IDENT4: [[f64; 4]; 4] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// Runtime state for Scene Mode (never modifies the `.tn` document).
#[derive(Clone, Debug, Default)]
pub struct GarageState {
    pub enabled: bool,
    /// Smooth transition opacity: `0.0` = Normal Mode, `1.0` = fully visible Garage Mode.
    pub transition: f32,
    /// Last frame timestamp (seconds) for smooth delta-time animation.
    last_time: Option<f64>,
    pub placement: Option<PlacementResult>,
    /// User's manual translation offset (mm, Z-up) relative to the stationary solid.
    pub manual_offset: Vec3,
    /// User's manual rotation about world Z (radians) relative to the stationary solid.
    pub manual_yaw: f64,
    /// Smoothly interpolated garage transform (world-space) currently being rendered.
    env_tx: [f64; 3],
    env_yaw: f64,
    env_initialized: bool,
    /// Snapshot captured at the start of a gizmo drag.
    drag_origin_offset: Vec3,
    drag_origin_yaw: f64,
    /// Saved camera states so Normal <-> Scene switches are lossless.
    pub saved_normal_camera: Option<Camera>,
    pub saved_scene_camera: Option<Camera>,
    /// Last GPU load error, if any (cleared on retry or toggle).
    pub load_error: Option<String>,
    /// Last model bounds used for automatic placement.
    last_bounds: Option<Bounds>,
}

/// True when Garage Scene Mode is currently enabled.
pub fn on(app: &SolveApp) -> bool {
    app.garage.enabled
}

/// True when the garage is enabled or still smoothly fading out.
pub fn visible(app: &SolveApp) -> bool {
    app.garage.enabled || app.garage.transition > 0.001
}

/// Smoothstep easing curve on `[0, 1]`.
fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Compute the combined world-space bounds (mm, Z-up) of visible CAD bodies in the active document.
pub fn model_bounds(app: &SolveApp) -> Bounds {
    let bb = crate::viewport::model_bounds(app);
    if bb.is_empty() { Bounds::default() } else { Bounds { min: bb.min, max: bb.max } }
}

/// Current world-space 4×4 matrix placing the garage around the stationary solid.
pub fn env_matrix_f64(app: &SolveApp) -> [[f64; 4]; 4] {
    if !app.garage.env_initialized {
        if let Some(p) = &app.garage.placement {
            return p.garage_transform(app.garage.manual_offset, app.garage.manual_yaw);
        }
        return IDENT4;
    }
    let (s, c) = app.garage.env_yaw.sin_cos();
    let [tx, ty, tz] = app.garage.env_tx;
    [[c, s, 0.0, 0.0], [-s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [tx, ty, tz, 1.0]]
}

fn env_matrix_f32(m: &[[f64; 4]; 4]) -> [[f32; 4]; 4] {
    m.map(|col| col.map(|v| v as f32))
}

fn extract_tx_yaw(m: &[[f64; 4]; 4]) -> ([f64; 3], f64) {
    let tx = [m[3][0], m[3][1], m[3][2]];
    let yaw = m[0][1].atan2(m[0][0]);
    (tx, yaw)
}

fn bounds_changed(a: Option<&Bounds>, b: &Bounds) -> bool {
    let Some(a) = a else { return true };
    if a.is_empty() != b.is_empty() {
        return true;
    }
    if a.is_empty() {
        return false;
    }
    (a.min.x - b.min.x).abs() > 1.0
        || (a.min.y - b.min.y).abs() > 1.0
        || (a.min.z - b.min.z).abs() > 1.0
        || (a.max.x - b.max.x).abs() > 1.0
        || (a.max.y - b.max.y).abs() > 1.0
        || (a.max.z - b.max.z).abs() > 1.0
}

/// Update placement if the model/sketch bounds changed (e.g. while sketching or extruding).
/// Empty models and small sketches sit on the green cutting mat; anything larger moves
/// automatically to the yellow floor zone.
fn refresh_placement_if_needed(app: &mut SolveApp) {
    let bounds = model_bounds(app);
    if !bounds_changed(app.garage.last_bounds.as_ref(), &bounds) && app.garage.placement.is_some() {
        return;
    }
    let prev_zone = app.garage.placement.as_ref().map(|p| p.zone);
    let cfg = GarageConfig::default();
    let placement = compute_placement(&bounds, &cfg, app.preferences.garage_zone_margin_mm);
    let zone_changed = prev_zone.is_some() && prev_zone != Some(placement.zone);
    if zone_changed {
        // When automatically shifting from workbench mat to large-part floor, clear manual offset.
        app.garage.manual_offset = Vec3::ZERO;
        app.garage.manual_yaw = 0.0;
    }
    if zone_changed || prev_zone.is_none() {
        app.set_status(placement.message.clone(), false);
    }
    app.garage.last_bounds = Some(bounds);
    app.garage.placement = Some(placement);
}

/// Advance the smooth fade transition and smooth garage-to-model sliding.
/// Returns `true` if another animation frame should be requested.
pub fn tick(app: &mut SolveApp) -> bool {
    let now = app.now;
    let dt = match app.garage.last_time {
        Some(prev) => (now - prev).clamp(0.0, 0.05) as f32,
        None => 1.0 / 60.0,
    };
    app.garage.last_time = Some(now);

    let mut animating = false;

    // 1. Keep placement synced to live sketch/solid geometry while in Garage Mode.
    if app.garage.enabled {
        refresh_placement_if_needed(app);
    }

    // 2. Smooth continuous opacity transition (0.0 = Normal, 1.0 = Garage).
    let target_t = if app.garage.enabled { 1.0 } else { 0.0 };
    if (app.garage.transition - target_t).abs() > 0.001 {
        let speed = 2.6; // ~0.38s smooth fade
        if app.garage.transition < target_t {
            app.garage.transition = (app.garage.transition + dt * speed).min(target_t);
        } else {
            app.garage.transition = (app.garage.transition - dt * speed).max(target_t);
        }
        animating = true;
    } else {
        app.garage.transition = target_t;
    }

    // 3. Smoothly slide/rotate the garage around the stationary solid (for zone shifts & gizmo).
    if let Some(p) = &app.garage.placement {
        let target_m = p.garage_transform(app.garage.manual_offset, app.garage.manual_yaw);
        let (target_tx, target_yaw) = extract_tx_yaw(&target_m);
        if !app.garage.env_initialized {
            app.garage.env_tx = target_tx;
            app.garage.env_yaw = target_yaw;
            app.garage.env_initialized = true;
        } else {
            let alpha = 1.0 - f64::from((-dt * 10.0).exp());
            let mut moved = false;
            for i in 0..3 {
                let diff = target_tx[i] - app.garage.env_tx[i];
                if diff.abs() > 0.25 {
                    app.garage.env_tx[i] += diff * alpha;
                    moved = true;
                } else {
                    app.garage.env_tx[i] = target_tx[i];
                }
            }
            // Shortest angular delta
            let mut dyaw = target_yaw - app.garage.env_yaw;
            while dyaw > std::f64::consts::PI {
                dyaw -= std::f64::consts::TAU;
            }
            while dyaw < -std::f64::consts::PI {
                dyaw += std::f64::consts::TAU;
            }
            if dyaw.abs() > 1e-4 {
                app.garage.env_yaw += dyaw * alpha;
                moved = true;
            } else {
                app.garage.env_yaw = target_yaw;
            }
            if moved {
                animating = true;
            }
        }
    }

    animating
}

/// Toggle between Normal Mode and Garage Scene Mode with a smooth continuous transition.
/// The CAD solid **never moves** — the garage smoothly fits around it and fades in/out.
pub fn toggle(app: &mut SolveApp) {
    app.cam_anim = None;
    if app.garage.enabled {
        // Leave Scene Mode: save scene camera, begin smooth fade-out, smoothly restore Normal camera.
        app.garage.saved_scene_camera = Some(app.cam);
        app.garage.enabled = false;
        if let Some(normal) = app.garage.saved_normal_camera.take() {
            app.cam_anim = Some(tanit_viewport::CameraAnim::new(app.cam, normal, app.now));
        }
        app.set_status("Returning to Normal Mode", false);
        return;
    }

    // Enter Scene Mode: save Normal camera, compute placement around stationary solid, fade in.
    app.garage.saved_normal_camera = Some(app.cam);
    app.garage.enabled = true;
    app.garage.load_error = None;
    let cfg = GarageConfig::default();
    let bounds = model_bounds(app);
    let placement = compute_placement(&bounds, &cfg, app.preferences.garage_zone_margin_mm);
    let target_m = placement.garage_transform(Vec3::ZERO, 0.0);
    let (target_tx, target_yaw) = extract_tx_yaw(&target_m);
    app.garage.env_tx = target_tx;
    app.garage.env_yaw = target_yaw;
    app.garage.env_initialized = true;
    app.garage.last_bounds = Some(bounds);
    app.garage.manual_offset = Vec3::ZERO;
    app.garage.manual_yaw = 0.0;
    app.set_status(placement.message.clone(), false);

    // Keep the camera aimed smoothly at the stationary solid, only gently confining it inside the garage.
    let mut target_cam = app.cam;
    if !(target_cam.fov > 0.2) {
        target_cam.fov = 52.0_f64.to_radians();
    }
    confine_camera_in_garage(&mut target_cam, &cfg, &target_m);
    app.garage.placement = Some(placement);
    app.cam_anim = Some(tanit_viewport::CameraAnim::new(app.cam, target_cam, app.now));
}

/// Clear manual gizmo offsets and re-run automatic placement for the current model.
pub fn reset_placement(app: &mut SolveApp) {
    let cfg = GarageConfig::default();
    let bounds = model_bounds(app);
    let placement = compute_placement(&bounds, &cfg, app.preferences.garage_zone_margin_mm);
    app.garage.last_bounds = Some(bounds);
    app.garage.manual_offset = Vec3::ZERO;
    app.garage.manual_yaw = 0.0;
    app.set_status(placement.message.clone(), false);
    app.garage.placement = Some(placement);
}

/// Clamp the active camera inside the transformed garage box when Scene Mode is enabled.
pub fn confine_if_active(app: &mut SolveApp) {
    if app.garage.enabled {
        let m = env_matrix_f64(app);
        confine_camera_in_garage(&mut app.cam, &GarageConfig::default(), &m);
    }
}

/// Return a confined copy of `cam` for rendering while Scene Mode is active.
pub fn confine_camera_copy(app: &SolveApp, mut cam: Camera) -> Camera {
    if app.garage.enabled {
        let m = env_matrix_f64(app);
        confine_camera_in_garage(&mut cam, &GarageConfig::default(), &m);
    }
    cam
}

/// World-space bounding box of the transformed garage interior (mm, Z-up).
pub fn room_bounds(app: &SolveApp) -> Bounds {
    let m = env_matrix_f64(app);
    transformed_room_bounds(&GarageConfig::default(), &m)
}

/// Synchronize the lazy `GarageGpu` renderer state with `app.garage` and `app.preferences`.
pub fn sync_gpu(app: &mut SolveApp, rs: &egui_wgpu::RenderState) {
    let _animating = tick(app);
    let fade = smoothstep(app.garage.transition);
    let want_visible = app.garage.enabled || fade > 0.001;
    let ambient = app.preferences.garage_ambient;
    let intensity = app.preferences.garage_light_intensity;
    let quality = GarageQuality::from_name(&app.preferences.garage_quality);
    let custom_path = app.preferences.garage_custom_glb.clone();
    let model = env_matrix_f32(&env_matrix_f64(app));

    let mut w = rs.renderer.write();
    let Some(renderer) = w.callback_resources.get_mut::<tanit_viewport_gpu::view::Renderer>() else {
        return;
    };

    if want_visible && !renderer.garage_loaded() && app.garage.load_error.is_none() {
        #[cfg(not(target_arch = "wasm32"))]
        let loaded = if !custom_path.trim().is_empty() {
            match std::fs::read(custom_path.trim()) {
                Ok(bytes) => renderer.ensure_garage_loaded(&rs.device, &rs.queue, &bytes),
                Err(e) => Err(format!("could not read custom garage GLB ({custom_path}): {e}")),
            }
        } else {
            renderer.ensure_garage_loaded(&rs.device, &rs.queue, tanit_viewport_gpu::garage::BUNDLED_GARAGE_GLB)
        };
        #[cfg(target_arch = "wasm32")]
        let loaded: Result<(), String> = {
            let _ = custom_path;
            Err("Bundled native garage GLB is unavailable in this web build".into())
        };
        if let Err(err) = loaded {
            app.set_status(err.clone(), true);
            app.garage.load_error = Some(err);
            app.garage.enabled = false;
            app.garage.transition = 0.0;
            renderer.set_garage_state(0.0, model, ambient, intensity, quality);
            return;
        }
    }

    renderer.set_garage_state(fade, model, ambient, intensity, quality);
}

/// Draw and handle the 3D move/rotate gizmo (`Triad`) on the workbench mat or garage floor.
/// Adjusts the garage position/yaw relative to the stationary solid; Z is clamped so the solid
/// can never sink below the table or floor.
pub fn draw_gizmo(app: &mut SolveApp, ui: &mut egui::Ui, painter: &egui::Painter, proj: &crate::viewport::Proj) {
    // Keep repainting smoothly while fading in/out or sliding between zones.
    let target_t = if app.garage.enabled { 1.0 } else { 0.0 };
    if (app.garage.transition - target_t).abs() > 0.001 {
        ui.ctx().request_repaint();
    }
    if !app.garage.enabled || !app.preferences.garage_show_gizmo {
        return;
    }
    let Some(placement) = app.garage.placement.clone() else { return };
    if placement.zone == PlacementZone::ExceedsSpace {
        return;
    }
    let center = placement.gizmo_center(app.garage.manual_offset);
    let triad =
        Triad { center, translate: true, rotate: true, frame: [Vec3::X, Vec3::Y, Vec3::Z], axes: [true, true, false], rings: [false, false, true] };
    let id = egui::Id::unique("garage_scene_gizmo");
    let Some(drag) = crate::gizmo::show(ui, painter, proj, id, &triad, 1.0) else { return };
    if drag.started {
        app.garage.drag_origin_offset = app.garage.manual_offset;
        app.garage.drag_origin_yaw = app.garage.manual_yaw;
    }
    let cfg = GarageConfig::default();
    let zone = match placement.zone {
        PlacementZone::WorkbenchMat => cfg.workbench_mat,
        PlacementZone::GarageFloor | PlacementZone::ExceedsSpace => cfg.floor_zone,
    };
    let half_x = (zone.usable_size_xy[0] * 0.5).max(50.0);
    let half_y = (zone.usable_size_xy[1] * 0.5).max(50.0);

    match drag.change {
        Change::Translate(delta) => {
            app.garage.manual_offset.x = (app.garage.drag_origin_offset.x + delta.x).clamp(-half_x, half_x);
            app.garage.manual_offset.y = (app.garage.drag_origin_offset.y + delta.y).clamp(-half_y, half_y);
            // Solid never sinks below the table/floor.
            app.garage.manual_offset.z = 0.0;
        }
        Change::Rotate { axis: 2, angle } => {
            app.garage.manual_yaw = app.garage.drag_origin_yaw + angle;
        }
        Change::Rotate { .. } => {}
    }
}
