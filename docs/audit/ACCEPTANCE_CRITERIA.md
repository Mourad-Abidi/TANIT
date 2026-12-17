# TANIT Architecture & Identity Acceptance Criteria

## 1. Objective

This document establishes 10 formal acceptance criteria to verify that the remediation strategy has successfully established **TANIT** as the single authoritative application identity while preserving inherited technical components and existing user data.

---

## 2. 10 Formal Acceptance Criteria

### Criterion 1: Single Authoritative Identity
- **Definition:** AI coding agents and documentation recognize **TANIT** as the sole application being developed in this repository.
- **Verification:** `AGENTS.md` header title is `# TANIT: instructions for agents` and `CLAUDE.md` / `GEMINI.md` import `AGENTS.md`.

### Criterion 2: Zero Broken Skill Router Paths
- **Definition:** Every skill path listed in `AGENTS.md` resolves to an existing file in `.agents/skills/` or `skills/`.
- **Verification Command:**
  ```bash
  cargo xtask skills
  ```
- **Pass Condition:** `cargo xtask skills` exits with code 0.

### Criterion 3: Unified `tanit-*` Skill Naming
- **Definition:** All developer skills (`.agents/skills/tanit-*`) and MCP skills (`skills/tanit-*`) use `tanit-` folder names and `name` attributes.
- **Verification:** No `solidcraft-*` skill folders remain in `.agents/skills/` or `skills/`.

### Criterion 4: Clean Removal of Parallel Legacy Applications
- **Definition:** Duplicate application packages (`apps/solidcraft`, `apps/solidcraft-cli`, `apps/solidcraft-web`, `apps/solidcraft-quicklook`) are removed from `Cargo.toml` workspace members and disk.
- **Verification Command:**
  ```bash
  cargo check --workspace
  ```
- **Pass Condition:** Workspace compiles cleanly without any `apps/solidcraft*` packages.

### Criterion 5: `xtask` & Script Target Alignment
- **Definition:** All `xtask` build tasks (`book`, `features`, `i18n`, `python`, `typescript`, `kernel_cases`) and CI scripts invoke `tanit-cli` and `apps/tanit-web`.
- **Verification Command:**
  ```bash
  cargo run --package xtask -- features
  cargo run --package xtask -- i18n
  ```
- **Pass Condition:** `xtask` commands execute successfully using `tanit-cli`.

### Criterion 6: CI/CD Pipeline Alignment
- **Definition:** Release workflows in `.github/workflows/release.yml` and `pages.yml` build and package TANIT release artifacts exclusively.
- **Verification:** `release.yml` sets `TANIT_VERSION` and packages `TANIT-*.AppImage` and `tanit-cli`.

### Criterion 7: Upstream Kernel Provenance & Functional Integrity
- **Definition:** The vendored B-rep geometry engine (`solidcore/`) remains fully functional and uncompromised as the engine foundation.
- **Verification Command:**
  ```bash
  cargo test -p solidcore-kernel
  ```
- **Pass Condition:** `solidcore` unit tests pass cleanly.

### Criterion 8: User Settings & Data Preservation
- **Definition:** `apps/tanit` checks `TANIT_SETTINGS_DIR` with `SOLIDCRAFT_SETTINGS_DIR` fallback and automatically migrates settings from `~/.config/SolidCraft` if present.
- **Verification Command:**
  ```bash
  cargo test --package tanit --lib
  ```
- **Pass Condition:** Settings directory fallback and migration logic pass unit tests.

### Criterion 9: Accurate Documentation Tree
- **Definition:** Root `README.md`, `CONTRIBUTING.md`, `ROADMAP.md`, and `docs/architecture.md` accurately describe TANIT architecture, build commands, and feature roadmap.
- **Verification:** Documentation mentions `cargo run --package tanit` and `tanit-cli`.

### Criterion 10: Full Verification Suite Pass
- **Definition:** The entire repository verification suite passes without warnings or failures.
- **Verification Command:**
  ```bash
  cargo xtask ci
  ```
- **Pass Condition:** `cargo xtask ci` exits with code 0.
