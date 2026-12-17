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

## 3. Submitting Pull Requests

1. Read [AGENTS.md](AGENTS.md) and [.agents/skills/tanit-contributing/SKILL.md](.agents/skills/tanit-contributing/SKILL.md).
2. Create a feature branch for your changes.
3. Ensure all tests pass (`cargo xtask ci`).
4. Include screenshots for any visible UI or viewport changes.
5. Open a Pull Request following the PR template.
