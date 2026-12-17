# TANIT Remediation Roadmap

## 1. Overview & Phased Strategy

This roadmap details a prioritized plan to eliminate identity ambiguity, clean up duplicate application targets, fix AI instruction routing, and establish TANIT as the sole application identity across the repository.

The remediation is organized into four distinct phases:
- **Phase P0 (Critical):** AI Agent instruction fix and skill router alignment (Immediate).
- **Phase P1 (High):** Application target cleanup, CI/CD pipeline alignment, and root documentation overhaul.
- **Phase P2 (Medium):** Internal library crate prefix standardization and technical docs cleanup.
- **Phase P3 (Low):** Code comment polishing and historical asset/test archiving.

---

## 2. Detailed Remediation Plan

### Phase P0 — Critical (COMPLETED)

#### Task P0.1: Update `AGENTS.md` Header & Hard Rules
- **Objective:** Change title from `# SolidCraft: instructions for agents` to `# TANIT: instructions for agents`.
- **Action:** Update all Hard Rules file links from `.agents/skills/solidcraft-*` to `.agents/skills/tanit-*`.
- **Files Affected:** `AGENTS.md`, `CLAUDE.md`.
- **Risk:** Low. High positive impact on AI agent accuracy.

#### Task P0.2: Align Skills Router Table in `AGENTS.md`
- **Objective:** Fix broken skill links in the router table.
- **Action:** Map all table entries to existing `.agents/skills/tanit-*` files.
- **Files Affected:** `AGENTS.md`.

#### Task P0.3: Rename & Update MCP Skills in `skills/`
- **Objective:** Harmonize MCP skills with TANIT branding.
- **Action:** Rename directories in `skills/`:
  - `skills/solidcraft-modeling` -> `skills/tanit-modeling`
  - `skills/solidcraft-editing` -> `skills/tanit-editing`
  - `skills/solidcraft-checking` -> `skills/tanit-checking`
  - `skills/solidcraft-sheetmetal` -> `skills/tanit-sheetmetal`
  - `skills/solidcraft-mechanisms` -> `skills/tanit-mechanisms`
  - `skills/solidcraft-plugins` -> `skills/tanit-plugins`
  - `skills/solidcraft-reporting` -> `skills/tanit-reporting`
- **Files Affected:** `skills/*/SKILL.md`.

#### Task P0.4: Update `xtask/src/skills.rs` Validator
- **Objective:** Update `xtask` router validation logic to expect `tanit-*` skills.
- **Action:** Update `LONG_SKILLS` array and path checking in `xtask/src/skills.rs`.
- **Files Affected:** `xtask/src/skills.rs`.

---

### Phase P1 — High (COMPLETED)

#### Task P1.1: Remove Duplicate Legacy Applications in `apps/`
- **Objective:** Eliminate parallel application targets (`apps/solidcraft*`).
- **Action:** Remove `apps/solidcraft`, `apps/solidcraft-cli`, `apps/solidcraft-web`, and `apps/solidcraft-quicklook` from `Cargo.toml` workspace members and archive/remove directories.
- **Files Affected:** `Cargo.toml`, `apps/`.
- **Dependency:** Verification that `apps/tanit*` builds independently.

#### Task P1.2: Update CI/CD Release Workflows
- **Objective:** Ensure release pipeline builds TANIT binaries only.
- **Action:** Update `.github/workflows/release.yml` and `.github/workflows/pages.yml`:
  - Change `SOLIDCRAFT_VERSION` env var to `TANIT_VERSION`.
  - Build `tanit-cli` and `tanit` AppImage targets exclusively.
- **Files Affected:** `.github/workflows/release.yml`, `.github/workflows/pages.yml`.

#### Task P1.3: Overhaul Root Documentation
- **Objective:** Update primary documentation to describe TANIT.
- **Action:** Rewrite `README.md`, `CONTRIBUTING.md`, and `ROADMAP.md` with TANIT branding, commands, and repository URLs.
- **Files Affected:** `README.md`, `CONTRIBUTING.md`, `ROADMAP.md`.

---

### Phase P2 — Medium (COMPLETED)

#### Task P2.1: Standardize Internal Library Crate Prefixes
- **Objective:** Evaluate renaming `solidcraft-*` library crates in `crates/` to `tanit-*` or `craft-*`.
- **Action:** Perform structured renaming of package names in `crates/*/Cargo.toml` and update root `Cargo.toml` workspace dependencies.
- **Files Affected:** `Cargo.toml`, `crates/*/Cargo.toml`.

#### Task P2.2: Update Desktop Integration & Platform Assets
- **Objective:** Clean up launcher entries and icons.
- **Action:** Remove legacy `solidcraft.desktop` and update `assets/platforms/` to use `tanit.desktop`.
- **Files Affected:** `assets/platforms/`, `assets/icons/`.

---

### Phase P3 — Low (Cosmetic & Historical Cleanup)

#### Task P3.1: Code Comments & Internal Strings Cleanup
- **Objective:** Polish residual internal code comments across `crates/`.
- **Files Affected:** Miscellaneous source files in `crates/`.

---

## 3. Implementation Order Summary

```mermaid
graph TD
    P0_1[P0.1: Fix AGENTS.md Header] --> P0_2[P0.2: Fix AGENTS.md Router Links]
    P0_2 --> P0_3[P0.3: Rename skills/ to tanit-*]
    P0_3 --> P0_4[P0.4: Update xtask skills.rs]
    P0_4 --> P1_1[P1.1: Remove apps/solidcraft*]
    P1_1 --> P1_2[P1.2: Update CI release.yml]
    P1_2 --> P1_3[P1.3: Overhaul README & docs]
    P1_3 --> P2_1[P2.1: Standardize crate prefixes]
    P2_1 --> P3_1[P3.1: Final polish & comments]
```
