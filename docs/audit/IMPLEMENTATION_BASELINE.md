# TANIT Implementation Baseline Report

## 1. Overview & Baseline Timestamp

- **Date / Execution Session:** Initial Baseline recorded before Stage 1 execution.
- **Git Branch:** `main`
- **Git Status:** 0 modified files, 0 deleted files. Untracked directory: `docs/audit/` (audit documentation created during planning phase).
- **Compilation Baseline:**
  - `cargo check --package tanit-cli --package xtask` **PASSED** (0 errors, 1 deprecation warning in dependency).
  - Target packages: `tanit-cli`, `xtask`, `solidcraft-engine`, `solidcore-kernel`.

---

## 2. Pre-Implementation Component Inventory

### AI Agent Files:
- `AGENTS.md`: `# SolidCraft: instructions for agents` (Header contains legacy branding; router table lists broken `.agents/skills/solidcraft-*` paths).
- `CLAUDE.md`: Imports `@AGENTS.md`.
- `GEMINI.md`: Empty file.
- `.agents/skills/`: 21 skills, all prefixed `tanit-*`.
- `skills/`: 7 skills, all prefixed `solidcraft-*`.

### Applications (`apps/`):
- `apps/tanit` & `apps/solidcraft`
- `apps/tanit-cli` & `apps/solidcraft-cli`
- `apps/tanit-web` & `apps/solidcraft-web`
- `apps/tanit-quicklook` & `apps/solidcraft-quicklook`

### Build Tools & Automation:
- `xtask/src/skills.rs`: Hardcoded `LONG_SKILLS` array with `solidcraft-*` skill names.
- `xtask/src/book.rs`, `features.rs`, `i18n.rs`, `python.rs`, `typescript.rs`, `kernel_cases.rs`: References to `solidcraft-cli`.
- `.github/workflows/release.yml`: References to `SOLIDCRAFT_VERSION` and `solidcraft-cli`.

---

## 3. Pre-existing Failures & Limitations

- No pre-existing build failures identified in core packages `tanit-cli` or `xtask`.
- `cargo check --package tanit-cli --package xtask` compiled cleanly in `dev` profile.
