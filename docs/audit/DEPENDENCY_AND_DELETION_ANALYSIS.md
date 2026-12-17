# TANIT Dependency & Deletion Analysis

## 1. Technical Scope & Identity Delineation

This analysis evaluates the safety of removing duplicate application directories and renaming components in TANIT.

### Identity Boundaries:
- **TANIT:** The primary application identity, binary targets (`tanit`, `tanit-cli`, `tanit-web`), UI branding, user settings, desktop launcher, and AI agent context.
- **SolidCraft:** Upstream historical project from which TANIT evolved.
- **`solidcore` (`solidcore/`):** Vendored upstream B-rep geometry engine facade and mathematics library. Retained as an inherited engine foundation.
- **Internal Crate Prefixes (`solidcraft-*`):** 50+ library crates in `crates/` (e.g. `solidcraft-sketch`, `solidcraft-engine`). These are internal Rust package names and may retain historical prefixes when technically justified.

---

## 2. Application Directory Duplication Analysis

`apps/` contains two parallel application suites:

| Active Target (`apps/tanit*`) | Legacy Duplicate (`apps/solidcraft*`) | Rust Code Diffs | Recommendation |
|---|---|---|---|
| `apps/tanit` | `apps/solidcraft` | `user_agent("TANIT")`, `TANIT_SETTINGS_DIR`, `tanit.rs` bin | **Retain `apps/tanit`, remove `apps/solidcraft`** |
| `apps/tanit-cli` | `apps/solidcraft-cli` | Package name `tanit-cli`, lib name `tanit_cli` | **Retain `apps/tanit-cli`, remove `apps/solidcraft-cli`** |
| `apps/tanit-web` | `apps/solidcraft-web` | `manifest.webmanifest` TANIT branding, HTML title | **Retain `apps/tanit-web`, remove `apps/solidcraft-web`** |
| `apps/tanit-quicklook` | `apps/solidcraft-quicklook` | Extension names `tanit-thumbnail-extension` | **Retain `apps/tanit-quicklook`, remove `apps/solidcraft-quicklook`** |

### Code Differences Findings:
Analysis of the 11 differing files between `apps/tanit` and `apps/solidcraft` confirmed that `apps/tanit` is fully featured and contains all engine integration capabilities of `apps/solidcraft`, updated for TANIT user agent strings and settings directories.

---

## 3. `xtask` & Script Dependency Audit

Before `apps/solidcraft*` can be safely deleted, the following `xtask` build modules and CI scripts must be redirected from `solidcraft-cli` to `tanit-cli`:

| File Path | Hardcoded Reference | Operation | Required Update |
|---|---|---|---|
| `xtask/src/book.rs` | `cargo build -p solidcraft-cli` | Renders documentation book snapshots | Change to `-p tanit-cli` |
| `xtask/src/features.rs` | `solidcraft-cli commands` | Generates feature list | Change to `tanit-cli commands` |
| `xtask/src/i18n.rs` | `solidcraft-cli commands` | Checks i18n translation coverage | Change to `tanit-cli commands` |
| `xtask/src/python.rs` | `cargo build -p solidcraft-cli` | Generates Python client bindings | Change to `-p tanit-cli` |
| `xtask/src/typescript.rs` | `solidcraft-cli commands --schemas` | Generates TypeScript bindings | Change to `tanit-cli commands --schemas` |
| `xtask/src/kernel_cases.rs` | `solidcraft-cli kernel-cases` | Runs kernel regression test cases | Change to `tanit-cli kernel-cases` |
| `xtask/src/web_offline.rs` | `apps/solidcraft-web/Trunk.toml` | Serves web app offline worker | Change to `apps/tanit-web/Trunk.toml` |
| `xtask/src/app_icons.rs` | `cargo run -p solidcraft-cli -- icon` | Generates icon assets | Change to `-p tanit-cli` |
| `scripts/ci/affected.py` | `"apps/solidcraft-cli/"` | Calculates affected CI test matrix | Change to `"apps/tanit-cli/"` |
| `scripts/ci/python-client.sh` | `<path to solidcraft-cli>` | Integration test script | Change to `<path to tanit-cli>` |
| `scripts/ci/typescript-client.sh` | `<path to solidcraft-cli>` | Integration test script | Change to `<path to tanit-cli>` |

---

## 4. Deletion Safety Execution Protocol

To ensure deletion of `apps/solidcraft*` does not break workspace builds or test suites:

1. **Step 1:** Modify `xtask/src/*.rs` and `scripts/ci/*` to invoke `tanit-cli` and `apps/tanit-web`.
2. **Step 2:** Run `cargo check --package xtask` to verify build task compilation.
3. **Step 3:** Remove `apps/solidcraft`, `apps/solidcraft-cli`, `apps/solidcraft-web`, and `apps/solidcraft-quicklook` from `Cargo.toml` workspace `members`.
4. **Step 4:** Delete the physical `apps/solidcraft*` directories.
5. **Step 5:** Execute `cargo check --workspace` and `cargo xtask ci` to confirm clean compilation and testing.
