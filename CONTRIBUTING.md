# Contributing to TANIT

Thank you for your interest in contributing to **TANIT**! TANIT is a clean-room Rust parametric CAD application.

---

## 1. Ground Rules & Code Integrity

1. **Clean-Room Independence:** Never inspect, copy, or adapt code, icons, formulas, or assets from commercial CAD software or GPL-licensed CAD projects (OpenCASCADE, FreeCAD, SolveSpace, CadQuery, LibreCAD, QCAD). See [.agents/skills/tanit-ground-rules/SKILL.md](.agents/skills/tanit-ground-rules/SKILL.md).
2. **Crash Safety:** Non-test code must never call `unwrap()`, `expect()`, or `panic!`. All hostile or invalid user input must return a `Result`. See [.agents/skills/tanit-crash-safety/SKILL.md](.agents/skills/tanit-crash-safety/SKILL.md).
3. **Layer Separation:** Geometry mathematics belongs in `solidcore/`. Feature crates in `crates/` manage parameter selections and engine calls. See [.agents/skills/tanit-layers/SKILL.md](.agents/skills/tanit-layers/SKILL.md).
4. **Command Architecture:** Every user action is a command. Programmatic calls must never pop up UI dialogs. See [.agents/skills/tanit-commands/SKILL.md](.agents/skills/tanit-commands/SKILL.md).

---

## 2. Setting Up Your Environment

### Build & Test Commands

- **Build Desktop App:**
  ```bash
  cargo build --package tanit
  ```
- **Build CLI Target:**
  ```bash
  cargo build --package tanit-cli
  ```
- **Run Skill & Instruction Checks:**
  ```bash
  cargo run --package xtask -- skills
  ```
- **Run Pre-Push Verification Suite:**
  ```bash
  cargo run --package xtask -- ci
  ```

---

## 3. Release Preparation & Version Management

TANIT follows a unified NATO phonetic versioning scheme (`v<Codename><Iteration>`, e.g., `vAlpha1.0`, `vAlpha1.5`). See [VERSIONING.md](VERSIONING.md) for full details.

### 3.1 Identifying & Updating Version References

When preparing a release, maintainers and contributors must ensure version identifiers remain synchronized across:
- `Cargo.toml` (`[workspace.package] version`)
- Application metadata and packaging scripts (`packaging/env.sh`, `packaging/linux/package.sh`)
- Relevant documentation (`README.md`, `VERSIONING.md`)

*Do not arbitrarily bump versions in pull requests unless specifically preparing a scheduled release.*

### 3.2 Cargo SemVer Mapping Rule
Because Cargo strictly requires numeric Semantic Versioning (`MAJOR.MINOR.PATCH[-prerelease]`) in `Cargo.toml`, NATO release tags map to valid Cargo SemVer strings:
- `vAlpha1.0` $\rightarrow$ `1.0-alpha`
- `vAlpha1.5` $\rightarrow$ `1.5-alpha`
- `vBravo3.5` $\rightarrow$ `3.5-bravo`
- **Formula:** `<iteration>-<codenamelower>`

### 3.3 Stable vs. Unstable Release Classification

- **Stable Release (`STABLE`):** The first release of a NATO generation (`vX1.0`, e.g., `vAlpha1.0`, `vBravo1.0`).
- **Unstable Release (`UNSTABLE — NOT FOR PRODUCTION`):** All intermediate weekly releases (`vAlpha1.5`, `vAlpha2.0`, `vAlpha2.5`, etc.).

### 3.4 Tagging & GitHub Release Guidelines

1. **Tag Format:** Tags must follow `v<Codename><Iteration>` (e.g., `vAlpha1.0`, `vAlpha1.5`).
2. **Publishing Stable Releases (`vX1.0`):**
   - Create release tag: `git tag -a vAlpha1.0 -m "TANIT Release vAlpha1.0 (STABLE)"`
   - Automated workflows will mark the release as stable (`prerelease: false`) and update the persistent `stable` Git tag / reference.
3. **Publishing Unstable Releases (`vX1.5`, `vX2.0`, etc.):**
   - Create release tag: `git tag -a vAlpha1.5 -m "TANIT Release vAlpha1.5 (UNSTABLE)"`
   - Automated workflows will mark the release as a pre-release (`prerelease: true`) and include mandatory instability warnings.
   - **Crucial Rule:** Unstable releases must **NEVER** overwrite or update the `stable` Git tag or stable release pointers.
4. **Preserving Release History:** Never delete or overwrite historical stable release assets.

---

## 4. Submitting Pull Requests

1. Read [AGENTS.md](AGENTS.md) and [.agents/skills/tanit-contributing/SKILL.md](.agents/skills/tanit-contributing/SKILL.md).
2. Create a feature branch for your changes.
3. Ensure all tests pass (`cargo xtask ci`).
4. Include screenshots for any visible UI or viewport changes.
5. Open a Pull Request following the PR template.
