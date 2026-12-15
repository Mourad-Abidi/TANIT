# TANIT Release Identity & AppImage Packaging Audit

This document details the root cause analysis, packaging fixes, and release artifact verification for the **TANIT** release build and AppImage pipeline.

## 1. Root Cause Analysis of Release Artifact Leaks

Previous release builds contained SolidCraft identity due to hardcoded parameters in the release packaging pipeline:
1. `packaging/env.sh` exported `APP_ID=io.tangencylabs.solidcraft`.
2. `packaging/linux/package.sh` invoked `cargo build` for `-p solidcraft` instead of `-p tanit`.
3. `packaging/linux/AppRun` referenced `io.tangencylabs.solidcraft.desktop` and `/usr/bin/solidcraft`.
4. `packaging/linux/nfpm.yaml` defined `name: solidcraft` and installed binary `/usr/bin/solidcraft`.
5. UI App Bar glyph `brand_mark_styled` in `crates/look/src/glyphs.rs` was drawing the old SolidCraft 3D cube mark.

---

## 2. Implemented Fixes in Release Pipeline

1. **Packaging Environment (`packaging/env.sh`)**:
   - Updated `APP_ID` to `tn.tanitengineering.tanit`.
   - Updated `make_icons()` to export `tn.tanitengineering.tanit.png` and `tanit.ico`.

2. **Linux Packaging Script (`packaging/linux/package.sh`)**:
   - Changed binary target to `-p tanit -p tanit-cli`.
   - Set output `BASENAME="tanit-$VERSION-linux-$ARCH"`.
   - Installed `/usr/bin/tanit` and `/usr/bin/tanit-cli` into `$STAGE`.
   - Created `$WORK/TANIT.AppDir` and output `$DIST/tanit-$VERSION-linux-$ARCH.AppImage`.

3. **AppImage Entry Point (`packaging/linux/AppRun`)**:
   - Updated `DESK_ID=tn.tanitengineering.tanit`.
   - Updated `CLI_MARKER` and `DESK_MARKER` to `X-TANIT-Generated=true`.
   - Set execution binary to `$APPDIR/usr/bin/tanit`.

4. **App Bar & UI Branding (`crates/look/src/glyphs.rs` & `assets/locales/en.json`)**:
   - Updated `brand_mark_styled` in `crates/look/src/glyphs.rs` to render the green TANIT figure icon.
   - Updated `usage.notice` in `assets/locales/en.json` to `"TANIT shares anonymous usage statistics..."`.

---

## 3. Verification & Artifact Inspection

- Executable binary: `usr/bin/tanit`
- AppImage file: `dist/release/tanit-0.63.0-linux-x86_64.AppImage`
- Desktop entry inside AppImage: `tn.tanitengineering.tanit.desktop`
- Window `app_id` / `StartupWMClass`: `tn.tanitengineering.tanit`
- Top-left window app bar mark: Green TANIT figure icon
- Notification toast text: `"TANIT shares anonymous usage statistics..."`
