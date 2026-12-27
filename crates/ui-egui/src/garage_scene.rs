//! Modular 3D Garage Scene Mode controller for TANIT.
//!
//! Owns runtime mode state, camera save/restore between Normal Mode and Scene Mode,
//! automatic workbench/floor placement, enclosed camera confinement, manual 3D gizmo
//! translation/rotation via [`crate::gizmo::Triad`], and lazy GPU asset synchronization.

use crate::SolveApp;
use crate::gizmo::{Change, Triad};
use cad_values::Vec3;
use tanit_viewport::Camera;
use tanit_viewport::vec::Bounds;
use tanit_viewport_gpu::garage::{GarageConfig, PlacementResult, PlacementZone, compute_placement, confine_camera};

/// Runtime state for Scene Mode (never modifies the `.tn` document).
#[derive(Clone, Debug, Default)]
pub struct GarageState {
    pub enabled: bool,
    pub placement: Option<PlacementResult>,
    /// User's manual translation offset (mm, Z-up) after automatic placement.
    pub manual_offset: Vec3,
    /// User's manual rotation about world Z (radians) after automatic placement.
    pub manual_yaw: f64,
    /// Snapshot captured at the start of a gizmo drag.
    drag_origin_offset: Vec3,
    drag_origin_yaw: f64,
    /// Saved camera states so Normal <-> Scene switches are lossless.
    pub saved_normal_camera: Option<Camera>,
    pub saved_scene_camera: Option<Camera>,
    /// Last GPU load error, if any (cleared on retry or toggle).
    pub load_error: Option<String>,
    /// Last model fingerprint used for automatic placement.
    last_bounds: Option<Bounds>,
}

/// True when Garage Scene Mode is currently active.
pub fn on(app: &SolveApp) -> bool {
    app.garage.enabled
}

/// Compute the combined world-space bounds (mm, Z-up) of visible CAD bodies in the active document.
pub fn model_bounds(app: &SolveApp) -> Bounds {
    let bb = crate::viewport::model_bounds(app);
    if bb.is_empty() { Bounds::default() } else { Bounds { min: bb.min, max: bb.max } }
}

/// Default framing camera inside the enclosed garage aimed at `placement`.
fn default_scene_camera(placement: &PlacementResult) -> Camera {
    let mut cam = Camera::default();
    cam.fov = 52.0_f64.to_radians();
    match placement.zone {
        PlacementZone::WorkbenchMat => {
            cam.target = Vec3::new(placement.anchor.x, placement.anchor.y, placement.surface_z + 180.0);
            cam.yaw = -0.35;
            cam.pitch = 0.28;
            cam.distance = 1650.0;
        }
        PlacementZone::GarageFloor | PlacementZone::ExceedsSpace => {
            cam.target = Vec3::new(placement.anchor.x, placement.anchor.y, 450.0);
            cam.yaw = -0.45;
            cam.pitch = 0.30;
            cam.distance = 1850.0;
        }
    }
    confine_camera(&mut cam, &GarageConfig::default());
    cam
}

/// Toggle between Normal Mode and Garage Scene Mode, preserving both cameras.
pub fn toggle(app: &mut SolveApp) {
    app.cam_anim = None;
    if app.garage.enabled {
        // Leave Scene Mode: save scene camera and restore Normal camera.
        app.garage.saved_scene_camera = Some(app.cam);
        app.garage.enabled = false;
        if let Some(normal) = app.garage.saved_normal_camera.take() {
            app.cam = normal;
        }
        app.set_status("Returned to Normal Mode", false);
        return;
    }

    // Enter Scene Mode: save Normal camera and compute automatic zone placement.
    app.garage.saved_normal_camera = Some(app.cam);
    app.garage.enabled = true;
    app.garage.load_error = None;
    let cfg = GarageConfig::default();
    let bounds = model_bounds(app);
    let placement = compute_placement(&bounds, &cfg, app.preferences.garage_zone_margin_mm);
    app.garage.last_bounds = Some(bounds);
    app.garage.manual_offset = Vec3::ZERO;
    app.garage.manual_yaw = 0.0;
    app.set_status(placement.message.clone(), false);

    let mut next_cam = app.garage.saved_scene_camera.unwrap_or_else(|| default_scene_camera(&placement));
    confine_camera(&mut next_cam, &cfg);
    app.garage.placement = Some(placement);
    app.cam = next_cam;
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

/// Clamp the active camera inside the enclosed garage when Scene Mode is enabled.
pub fn confine_if_active(app: &mut SolveApp) {
    if app.garage.enabled {
        confine_camera(&mut app.cam, &GarageConfig::default());
    }
}

/// Return a confined copy of `cam` for rendering while Scene Mode is active.
pub fn confine_camera_copy(app: &SolveApp, mut cam: Camera) -> Camera {
    if app.garage.enabled {
        confine_camera(&mut cam, &GarageConfig::default());
    }
    cam
}

/// World-space bounding box of the enclosed garage interior (mm, Z-up).
pub fn room_bounds() -> Bounds {
    let cfg = GarageConfig::default();
    Bounds { min: cfg.room_min, max: cfg.room_max }
}

/// Return the active model's GPU rigid-motion transform for Scene Mode, if enabled.
pub fn model_motion_rows(app: &SolveApp) -> Option<[[f32; 4]; 3]> {
    if !app.garage.enabled {
        return None;
    }
    let p = app.garage.placement.as_ref()?;
    Some(p.motion_rows(app.garage.manual_offset, app.garage.manual_yaw))
}

/// Synchronize the lazy `GarageGpu` renderer state with `app.garage` and `app.preferences`.
pub fn sync_gpu(app: &mut SolveApp, rs: &egui_wgpu::RenderState) {
    let active = app.garage.enabled;
    let ambient = app.preferences.garage_ambient;
    let intensity = app.preferences.garage_light_intensity;
    let custom_path = app.preferences.garage_custom_glb.clone();

    let mut w = rs.renderer.write();
    let Some(renderer) = w.callback_resources.get_mut::<tanit_viewport_gpu::view::Renderer>() else {
        return;
    };

    if active && !renderer.garage_loaded() && app.garage.load_error.is_none() {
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
            renderer.set_garage_active(false, ambient, intensity);
            return;
        }
    }

    renderer.set_garage_active(active, ambient, intensity);
}

/// Draw and handle the 3D move/rotate gizmo (`Triad`) on the workbench mat or garage floor.
pub fn draw_gizmo(app: &mut SolveApp, ui: &mut egui::Ui, painter: &egui::Painter, proj: &crate::viewport::Proj) {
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
            app.garage.manual_offset.z = 0.0;
        }
        Change::Rotate { axis: 2, angle } => {
            app.garage.manual_yaw = app.garage.drag_origin_yaw + angle;
        }
        Change::Rotate { .. } => {}
    }
}
