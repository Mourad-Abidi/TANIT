# TANIT Full Repository Audit Report

## 1. Introduction & Methodology

This audit examines the entire **TANIT** repository (19,998 files) to evaluate branding consistency, AI agent instruction alignment, application structure, build workflows, and documentation clarity. 

### Methodology:
- **Exhaustive Automated Search:** Pattern matching across all files (excluding `.git`, `target`, `node_modules`).
- **Semantic Code Inspection:** Analysis of `Cargo.toml` manifests, application entrypoints in `apps/`, library crates in `crates/`, and vendored kernel crates in `solidcore/`.
- **AI Instruction & Skill Audit:** Cross-referencing `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.agents/skills/`, `skills/`, and `xtask/src/skills.rs`.
- **Build & CI Pipeline Inspection:** Auditing `.github/workflows/`, `xtask/`, `Trunk.toml`, and release assets in `dist/`.

---

## 2. Comprehensive Area-by-Area Findings

### A. Project Identity & Application Branding
- **Application Directory Duplication:** `apps/` contains two parallel sets of applications:
  - `apps/tanit` (active target) vs `apps/solidcraft` (legacy duplicate).
  - `apps/tanit-cli` (active target) vs `apps/solidcraft-cli` (legacy duplicate).
  - `apps/tanit-web` (active target) vs `apps/solidcraft-web` (legacy duplicate).
  - `apps/tanit-quicklook` (active target) vs `apps/solidcraft-quicklook` (legacy duplicate).
- **Runtime User Agent & Config Directories:** `apps/tanit/src/lib.rs` has been partially updated (`user_agent("TANIT")`, `TANIT_SETTINGS_DIR`), whereas `apps/solidcraft/src/lib.rs` retains `user_agent("SolidCraft")` and `SOLIDCRAFT_SETTINGS_DIR`.
- **Web Manifests & HTML:** `apps/tanit-web/manifest.webmanifest` and `apps/tanit-web/index.html` use TANIT branding, while `apps/solidcraft-web/` retains SolidCraft metadata.
- **Desktop & OS Assets:** `assets/platforms/linux/` contains desktop launcher entries (`solidcraft.desktop` vs `tanit.desktop`). Icons under `assets/icons/app/` are partially migrated.

### B. Documentation Audit
- **Root Documentation (`README.md`, `CONTRIBUTING.md`, `ROADMAP.md`):**
  - `README.md`: Contains 3,100+ lines describing SolidCraft setup, repository URLs (`github.com/bherbruck/solidcraft`), build commands, and feature roadmap.
  - `CONTRIBUTING.md`: Focuses heavily on SolidCraft guidelines and legacy workflows.
  - `ROADMAP.md`: Mixed roadmap referencing both projects interchangeably.
- **Technical Specifications (`docs/`):**
  - Out of 755 files in `docs/`, **278 files contain 8,612 occurrences of SolidCraft**.
  - `docs/architecture.md` describes the architecture as "SolidCraft: clean-room Rust parametric CAD".
  - `docs/compatibility.md` covers historical file format compatibility.

### C. AI Agent Instructions & Skills Audit
- **Root Instruction Files (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`):**
  - `AGENTS.md` line 1 explicitly claims `# SolidCraft: instructions for agents`.
  - `AGENTS.md` Hard Rules reference non-existent paths:
    - `.agents/skills/solidcraft-packaging/SKILL.md` (actual: `.agents/skills/tanit-packaging/SKILL.md`).
    - `.agents/skills/solidcraft-ground-rules/SKILL.md` (actual: `.agents/skills/tanit-ground-rules/SKILL.md`).
    - `.agents/skills/solidcraft-commands/SKILL.md` (actual: `.agents/skills/tanit-commands/SKILL.md`).
    - `.agents/skills/solidcraft-layers/SKILL.md` (actual: `.agents/skills/tanit-layers/SKILL.md`).
    - `.agents/skills/solidcraft-repro-first/SKILL.md` (actual: `.agents/skills/tanit-repro-first/SKILL.md`).
    - `.agents/skills/solidcraft-contributing/SKILL.md` (actual: `.agents/skills/tanit-contributing/SKILL.md`).
- **Skill Folders (`.agents/skills/` vs `skills/`):**
  - `.agents/skills/`: Contains 21 developer skills, all named `tanit-*` (e.g. `tanit-ui`, `tanit-commands`).
  - `skills/`: Contains 7 MCP skills, all named `solidcraft-*` (e.g. `solidcraft-modeling`, `solidcraft-editing`, `solidcraft-sheetmetal`).
- **Verification Logic (`xtask/src/skills.rs`):**
  - `xtask/src/skills.rs` validates `AGENTS.md` against skill directories but contains hardcoded list `LONG_SKILLS = &["solidcraft-checking", ...]` expecting `solidcraft-*` skill names.

### D. Source Code & Architecture Audit
- **Application Layer (`apps/`):** Code in `apps/tanit` imports `solidcraft-*` crates from `crates/` (e.g., `solidcraft_engine`, `solidcraft_ui_egui`).
- **Library Layer (`crates/`):**
  - **3,192 files** across `crates/` contain **46,571 references to SolidCraft**.
  - Crate directory names and `Cargo.toml` package names use `solidcraft-` prefixes (`crates/sketch` -> `solidcraft-sketch`, `crates/engine` -> `solidcraft-engine`, `crates/ui-egui` -> `solidcraft-ui-egui`).
- **Kernel Layer (`solidcore/`):**
  - Contains **1,887 files** with **6,540 occurrences** of SolidCraft.
  - `solidcore` is the vendored B-rep geometry engine. It was historically named SolidCore/SolidCraft. This is an inherited upstream engine foundation.

### E. Build, Release & Distribution Audit
- **Workspace Cargo Manifest (`Cargo.toml`):**
  - `authors = ["SolidCraft contributors"]`
  - `repository = "https://github.com/bherbruck/solidcraft"`
  - Workspace members list both `apps/tanit*` and `apps/solidcraft*`.
- **CI Pipelines (`.github/workflows/`):**
  - `.github/workflows/release.yml`: Sets `SOLIDCRAFT_VERSION` environment variable, builds both `solidcraft-cli` and `tanit-cli`, but packages AppImage as `TANIT-...`.
- **Distribution Directory (`dist/`):**
  - Contains `solidcraft-cli-0.63.0-linux-x86_64.tar.gz` and `solidcraft-0.63.0-linux-x86_64.AppImage` alongside `tanit-0.63.0-linux-x86_64.AppImage`.

---

## 3. Core Recommendations Summary

1. **Fix `AGENTS.md` Immediately:** Rebrand title to TANIT and fix all broken `.agents/skills/tanit-*` links.
2. **Remove Parallel Legacy Applications:** Remove `apps/solidcraft*` crates and retain `apps/tanit*`.
3. **Harmonize MCP Skills:** Update `skills/solidcraft-*` to `skills/tanit-*` and update `xtask/src/skills.rs`.
4. **Update Workspace Metadata & CI:** Update root `Cargo.toml` repository/author metadata and `.github/workflows/release.yml`.
5. **Establish Clean Documentation Tree:** Overhaul `README.md` and `docs/` to clearly define TANIT as the application target and `solidcore` as the vendored geometry engine.
