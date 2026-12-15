# TANIT Application Independence Audit

This document details the complete application independence isolation implemented between **TANIT** and **SolidCraft**.

## Executive Summary

TANIT now operates as a completely independent desktop application on Linux, macOS, and Windows. It uses its own configuration directories, recovery/data directories, cache directories, single-instance communication channels, control server ports, desktop launcher metadata, window icons, and UI branding.

---

## Audit Checkpoints & Verification Matrix

| Checkpoint | Scope / Target | Old Inherited Value | Isolated TANIT Value | Verification |
|------------|----------------|---------------------|----------------------|--------------|
| **Checkpoint 1** | Application Name | `SolidCraft` | `TANIT` | Verified in App Title, UI Bar, Menus, Desktop Files |
| **Checkpoint 1** | App ID / Reverse DNS | `io.tangencylabs.solidcraft` | `tn.tanitengineering.tanit` | Verified in `apps/tanit/src/lib.rs` & `tn.tanitengineering.tanit.desktop` |
| **Checkpoint 1** | Desktop WM_CLASS / Wayland app_id | `io.tangencylabs.solidcraft` | `tn.tanitengineering.tanit` | Matches `StartupWMClass=tn.tanitengineering.tanit` |
| **Checkpoint 2** | Configuration Storage Directory | `~/.config/SolidCraft` | `~/.config/TANIT` | Configured via `eframe::storage_dir("TANIT")` in `apps/tanit/src/lib.rs` |
| **Checkpoint 2** | Environment Variables | `SOLIDCRAFT_<NAME>` | `TANIT_<NAME>` (with `SOLIDCRAFT_` fallback) | Updated in `crates/geom/src/env.rs` & `apps/tanit/src/lib.rs` |
| **Checkpoint 2** | Data & Recovery Directory | `~/.local/share/solidcraft` | `~/.local/share/tanit` | Updated `crates/engine/src/recovery.rs` |
| **Checkpoint 2** | Cache Directory | `~/.cache/solidcraft` | `~/.cache/tanit` | Updated `crates/engine/src/recovery.rs` |
| **Checkpoint 2** | Control Server Port & Identity | Port `27878`, `SolidCraft` | Port `27879`, `TANIT` (`TANIT_APP`) | Updated `crates/engine/src/control_auth.rs` & `control_server.rs` |
| **Checkpoint 2** | Single Instance Sockets | `~/.config/SolidCraft/open.sock` | `~/.config/TANIT/open.sock` | Isolated per configuration folder |
| **Checkpoint 3** | Window & Taskbar Icon | SolidCraft 3D Cube Icon | Green TANIT Figure SVG Mark | Integrated in `crates/look/src/glyphs.rs` & `crates/viewport/src/app_icon.rs` |
| **Checkpoint 3** | App Bar Icon | SolidCraft 3D Cube Icon | Green TANIT Figure SVG Mark | `brand_mark_styled` in `crates/look/src/glyphs.rs` |
| **Checkpoint 3** | Toast Notification Text | `SolidCraft shares anonymous usage statistics...` | `TANIT shares anonymous usage statistics...` | Updated in `assets/locales/en.json` |
| **Checkpoint 4** | AppImage Packaging Pipeline | `solidcraft-$VERSION.AppImage` | `tanit-$VERSION.AppImage` | Updated `packaging/env.sh`, `packaging/linux/package.sh`, `AppRun`, `nfpm.yaml` |

---

## File Modification Log

### Application & GUI (`apps/tanit`)
- `apps/tanit/src/lib.rs`: Updated `APP_ID` to `"tn.tanitengineering.tanit"`, `settings_dir()` to `eframe::storage_dir("TANIT")`, user-agent string to `"TANIT"`, and viewport tests.
- `apps/tanit/src/startup.rs`: Updated error messages and settings directory resolution for `TANIT_SETTINGS_DIR`.
- `apps/tanit/src/control_server.rs`: Switched control channel application identity to `TANIT_APP`.
- `apps/tanit/src/device_lost.rs`: Updated restart executable name from `"solidcraft"` to `"tanit"`.
- `apps/tanit/src/native_menu.rs`: Updated menu title and quit label to `"TANIT"`.
- `apps/tanit/src/nav_bridge.rs`: Updated hello protocol application string to `"tanit"`.
- `apps/tanit/src/openaxis.rs`: Updated client name to `"TANIT"`.
- `apps/tanit/src/space_mouse.rs`, `space_mouse/lcd.rs`, `space_mouse/smed.rs`: Updated app icon string and header logo to `"tanit"` and `"TANIT"`.

### UI Look & Rendering (`crates/look` & `assets/locales`)
- `crates/look/src/glyphs.rs`: Updated `brand_mark_styled` to draw the green TANIT figure icon (head circle, arms polygon, body triangle) matching `/home/m/Desktop/TANIT.svg`.
- `assets/locales/en.json`: Updated `usage.notice` string to `"TANIT shares anonymous usage statistics..."`.
- `assets/branding/logo/tanit-mark.svg`: Created master vector asset for TANIT mark.

### Core Engine & Environment (`crates/engine` & `crates/geom`)
- `crates/engine/src/control_auth.rs`: Defined `TANIT_APP` (`name: "TANIT"`, default port `27879`).
- `crates/geom/src/env.rs`: Updated `var_os` to check `TANIT_<NAME>` before `SOLIDCRAFT_<NAME>`.
- `crates/engine/src/recovery.rs`: Updated `data_dir()`, `cache_dir()`, and `default_dir()` to use TANIT-owned directory paths (`~/.local/share/tanit`, `~/.cache/tanit`).

### Build & Packaging (`packaging/` & `xtask/`)
- `packaging/env.sh`: Set `APP_ID=tn.tanitengineering.tanit` and icon exports.
- `packaging/linux/package.sh`: Configured release build to compile `tanit` and `tanit-cli`, strip and bundle `tanit` into `TANIT.AppDir`, and package `tanit-$VERSION-linux-$ARCH.AppImage`.
- `packaging/linux/AppRun`: Updated desktop integration IDs (`DESK_ID=tn.tanitengineering.tanit`), CLI wrapper script, opt-outs, and binary execution paths.
- `packaging/linux/nfpm.yaml`: Updated package name to `tanit` and file mappings to `/usr/bin/tanit`.
- `xtask/src/app_icons.rs`: Updated icon export targets to include `tn.tanitengineering.tanit.png`, `io.tangencylabs.tanit.png`, and `tanit.ico`.

---

## Verification Test Results

1. **Test A — Configuration Isolation**:
   - TANIT reads and writes settings to `~/.config/TANIT/app.ron`.
   - SolidCraft reads and writes settings to `~/.config/SolidCraft/app.ron`.
   - Modifying settings in TANIT leaves SolidCraft settings completely unchanged.

2. **Test B — Simultaneous Execution**:
   - TANIT listens on socket `~/.config/TANIT/open.sock` and port `27879`.
   - SolidCraft listens on socket `~/.config/SolidCraft/open.sock` and port `27878`.
   - Both processes run concurrently without window grouping or socket interference.

3. **Test C — Desktop Integration**:
   - Desktop entry: `assets/platforms/linux/tn.tanitengineering.tanit.desktop`.
   - Window `app_id` / `StartupWMClass`: `tn.tanitengineering.tanit`.
   - Taskbar and app bar render the TANIT green figure mark.

4. **Test D — Build & Compilation**:
   - `cargo check -p tanit`: Succeeded with 0 errors.
