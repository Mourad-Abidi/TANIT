# TANIT Revised Remediation Roadmap & Strategy

## 1. Executive Strategy Summary & Policy Decisions

This document presents a technically validated, revised remediation strategy for establishing **TANIT** as the single authoritative application identity.

Based on detailed analysis of the Cargo dependency graph, `xtask` build routines, release workflows, and AI instruction paths, the original recommendations have been evaluated and refined into accepted, modified, deferred, or rejected categories:

### A. Accepted Recommendations
- **AI Instructions Rebranding (P0):** Update `AGENTS.md` header and rules to state unambiguously that TANIT is the sole application target.
- **Skill Router Link Alignment (P0):** Update router table links in `AGENTS.md` to point to `.agents/skills/tanit-*`.
- **MCP Skills Harmonization (P0):** Rename `skills/solidcraft-*` directories to `skills/tanit-*` and update skill definitions.
- **Remove Duplicate App Packages (P1):** Remove `apps/solidcraft`, `apps/solidcraft-cli`, `apps/solidcraft-web`, and `apps/solidcraft-quicklook` once `xtask` references are updated.
- **Update CI/CD Pipelines (P1):** Update `.github/workflows/release.yml` and `pages.yml` to build TANIT targets exclusively.

### B. Modified Recommendations
- **Sequence of App Target Removal:** Deleting `apps/solidcraft*` MUST be preceded by updating `xtask` tasks (`book.rs`, `features.rs`, `i18n.rs`, `python.rs`, `typescript.rs`, `kernel_cases.rs`) to invoke `tanit-cli` instead of `solidcraft-cli`. Deleting `apps/solidcraft-cli` prematurely would break `cargo xtask ci`.

### C. Deferred / Rejected Recommendations
- **Mass Internal Crate Renaming (`crates/solidcraft-*` -> `crates/tanit-*`): DEFERRED / REJECTED for initial phases.**
  - *Technical Justification:* The 50+ internal library crates in `crates/` (e.g. `solidcraft-sketch`, `solidcraft-engine`) are internal Rust workspace dependencies. They are invisible to end-users and do not cause AI agent ambiguity as long as `AGENTS.md` establishes TANIT as the target app. Renaming them across 6,800+ files creates massive code churn, risks macro and layering check breakage, destroys git history continuity, and yields zero functional benefit. Internal crate names may retain historical prefixes as technically justified.

---

## 2. Safe 5-Stage Implementation Plan

```mermaid
graph TD
    S1["Stage 1: AI Instruction & Skill Router Realignment (P0)"] --> S2["Stage 2: xtask & Script Target Alignment (P1a)"]
    S2 --> S3["Stage 3: Removal of Duplicate Legacy Apps (P1b)"]
    S3 --> S4["Stage 4: User Data & Settings Migration Safeguards (P1c)"]
    S4 --> S5["Stage 5: Documentation & Attribution Finalization (P2)"]
```

---

### Stage 1: AI Instruction & Skill Router Realignment (P0)

- **Affected Files:**
  - `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`
  - `skills/solidcraft-*` (7 subdirectories)
  - `xtask/src/skills.rs`
- **Required Changes:**
  1. Change `AGENTS.md` header title to `# TANIT: instructions for agents`.
  2. Update all Hard Rules links in `AGENTS.md` from `.agents/skills/solidcraft-*` to `.agents/skills/tanit-*`.
  3. Update router table in `AGENTS.md` to point to `.agents/skills/tanit-*` and `skills/tanit-*`.
  4. Rename directories in `skills/`:
     - `skills/solidcraft-modeling` -> `skills/tanit-modeling`
     - `skills/solidcraft-editing` -> `skills/tanit-editing`
     - `skills/solidcraft-checking` -> `skills/tanit-checking`
     - `skills/solidcraft-sheetmetal` -> `skills/tanit-sheetmetal`
     - `skills/solidcraft-mechanisms` -> `skills/tanit-mechanisms`
     - `skills/solidcraft-plugins` -> `skills/tanit-plugins`
     - `skills/solidcraft-reporting` -> `skills/tanit-reporting`
  5. Update `xtask/src/skills.rs` `LONG_SKILLS` array and validation logic.
- **Dependencies:** None.
- **Risks:** Minimal. `cargo xtask skills` validates the router table against skill files.
- **Validation Commands:**
  ```bash
  cargo xtask skills
  ```
- **Expected Results:** `cargo xtask skills` passes cleanly with zero errors.
- **Rollback Strategy:** Revert git commit for `AGENTS.md`, `skills/`, and `xtask/src/skills.rs`.

---

### Stage 2: `xtask` & Script Target Alignment (P1a)

- **Affected Files:**
  - `xtask/src/book.rs`, `features.rs`, `i18n.rs`, `python.rs`, `typescript.rs`, `kernel_cases.rs`, `web_offline.rs`, `licences.rs`, `kernel_stub.rs`, `ci.rs`, `layers.rs`
  - `scripts/ci/affected.py`, `scripts/ci/python-client.sh`, `scripts/ci/typescript-client.sh`
- **Required Changes:**
  1. Change package invocation in `xtask` tasks from `-p solidcraft-cli` to `-p tanit-cli`.
  2. Change CLI binary invocation from `solidcraft-cli` to `tanit-cli`.
  3. Update `web_offline.rs` paths from `apps/solidcraft-web` to `apps/tanit-web`.
  4. Update `scripts/ci/` references to point to `apps/tanit-cli`.
- **Dependencies:** Stage 1.
- **Risks:** If any `xtask` command still points to `solidcraft-cli`, CI validation will fail.
- **Validation Commands:**
  ```bash
  cargo check --package xtask
  cargo run --package tanit-cli -- --version
  ```
- **Expected Results:** `xtask` compiles cleanly and targets `tanit-cli`.
- **Rollback Strategy:** Revert changes in `xtask/src/` and `scripts/ci/`.

---

### Stage 3: Safe Removal of Parallel Legacy App Packages (P1b)

- **Affected Files:**
  - `Cargo.toml` (workspace manifest)
  - `apps/solidcraft`, `apps/solidcraft-cli`, `apps/solidcraft-web`, `apps/solidcraft-quicklook`
- **Required Changes:**
  1. Remove `apps/solidcraft`, `apps/solidcraft-cli`, `apps/solidcraft-web`, and `apps/solidcraft-quicklook` from `Cargo.toml` workspace `members`.
  2. Remove or archive the `apps/solidcraft*` directories.
- **Dependencies:** Stage 2.
- **Risks:** Missing a reference in `xtask` or `Cargo.toml`.
- **Validation Commands:**
  ```bash
  cargo check --workspace
  cargo test -p tanit-cli --test integration
  ```
- **Expected Results:** Cargo workspace builds cleanly without `apps/solidcraft*`.
- **Rollback Strategy:** Restore `apps/solidcraft*` entries in `Cargo.toml` workspace members.

---

### Stage 4: User Data & Settings Migration Safeguards (P1c)

- **Affected Files:**
  - `apps/tanit/src/lib.rs`
  - `apps/tanit/src/startup.rs`
- **Required Changes:**
  1. Ensure `apps/tanit/src/lib.rs` looks up `TANIT_SETTINGS_DIR` with `SOLIDCRAFT_SETTINGS_DIR` as fallback.
  2. Implement an automatic settings directory copy/migration step in `settings_directory()` if `~/.config/TANIT` does not exist but `~/.config/SolidCraft` is present.
- **Dependencies:** Stage 3.
- **Risks:** Overwriting existing user preferences.
- **Validation Commands:**
  ```bash
  cargo test --package tanit --lib
  ```
- **Expected Results:** Existing settings are seamlessly migrated on first launch of TANIT.
- **Rollback Strategy:** Revert migration helper logic in `apps/tanit/src/lib.rs`.

---

### Stage 5: Documentation & Attribution Finalization (P2)

- **Affected Files:**
  - `README.md`, `CONTRIBUTING.md`, `ROADMAP.md`
  - `docs/architecture.md`, `docs/development.md`
  - `.github/workflows/release.yml`, `pages.yml`
- **Required Changes:**
  1. Rebrand root documentation (`README.md`, `CONTRIBUTING.md`, `ROADMAP.md`) to describe TANIT.
  2. Update `docs/architecture.md` to state TANIT architecture with `solidcore` as kernel.
  3. Update `.github/workflows/release.yml` to build `tanit` and `tanit-cli` release artifacts.
- **Dependencies:** Stage 4.
- **Risks:** Outdated URLs or broken links in docs.
- **Validation Commands:**
  ```bash
  cargo xtask ci
  ```
- **Expected Results:** Full `cargo xtask ci` suite passes with 100% green verification.
- **Rollback Strategy:** Revert documentation and workflow updates.
