# TANIT Inventory of SolidCraft References & Post-Transformation Verification

## Classification Categories Overview

This inventory categorizes discovered SolidCraft references across 6 standardized categories:

1. **Critical:** Causes AI agents or build scripts to target SolidCraft instead of TANIT.
2. **Incorrect identity:** User-facing legacy branding, parallel `apps/solidcraft` packages.
3. **Outdated documentation:** Markdown files describing SolidCraft architecture/workflows as active.
4. **Legacy but necessary:** Upstream kernel `solidcore/` references, license attributions, compatibility aliases.
5. **Harmless:** Historical references in changelogs or compatibility notes.
6. **Uncertain / Retained Internal:** Crate prefixes `solidcraft-*` in `crates/` retained as internal implementation details.

---

## Categorized Inventory & Status Table

| Item | File Path | Original Section | Problem Description | Category | Action Taken | Current Status |
|---|---|---|---|---|---|---|
| 1 | `AGENTS.md` | Line 1 | Misidentified project target as SolidCraft to AI agents | Critical | Rebranded title to `# TANIT: instructions for agents` | **RESOLVED / COMPLETED** |
| 2 | `AGENTS.md` | Lines 9-30 | Hard Rules linked to non-existent `solidcraft-*` skill paths | Critical | Updated paths to `.agents/skills/tanit-*` | **RESOLVED / COMPLETED** |
| 3 | `AGENTS.md` | Lines 32-55 | Router table pointed to legacy `solidcraft-*` paths | Critical | Aligned router table entries with `tanit-*` skills | **RESOLVED / COMPLETED** |
| 4 | `CLAUDE.md` | Line 1 | Imported unaligned `AGENTS.md` instructions | Critical | Retained `@AGENTS.md` redirect pointing to updated rules | **RESOLVED / COMPLETED** |
| 5 | `skills/tanit-modeling/SKILL.md` | Frontmatter & body | Instructed agents to build "SolidCraft models" | Critical | Renamed folder & skill to `tanit-modeling` | **RESOLVED / COMPLETED** |
| 6 | `skills/tanit-editing/SKILL.md` | Frontmatter & body | Instructed agents to edit "SolidCraft designs" | Critical | Renamed folder & skill to `tanit-editing` | **RESOLVED / COMPLETED** |
| 7 | `skills/tanit-checking/SKILL.md` | Frontmatter & body | MCP skill targeting SolidCraft | Critical | Renamed folder & skill to `tanit-checking` | **RESOLVED / COMPLETED** |
| 8 | `skills/tanit-sheetmetal/SKILL.md` | Frontmatter & body | MCP skill targeting SolidCraft sheet metal | Critical | Renamed folder & skill to `tanit-sheetmetal` | **RESOLVED / COMPLETED** |
| 9 | `skills/tanit-mechanisms/SKILL.md` | Frontmatter & body | MCP skill targeting SolidCraft assemblies | Critical | Renamed folder & skill to `tanit-mechanisms` | **RESOLVED / COMPLETED** |
| 10 | `skills/tanit-plugins/SKILL.md` | Frontmatter & body | MCP skill targeting SolidCraft plugins | Critical | Renamed folder & skill to `tanit-plugins` | **RESOLVED / COMPLETED** |
| 11 | `skills/tanit-reporting/SKILL.md` | Frontmatter & body | MCP skill targeting SolidCraft bug reports | Critical | Renamed folder & skill to `tanit-reporting` | **RESOLVED / COMPLETED** |
| 12 | `apps/solidcraft` | Package manifest | Duplicate legacy desktop application package | Incorrect identity | Removed directory & Cargo workspace entry | **RESOLVED / COMPLETED** |
| 13 | `apps/solidcraft-cli` | Package manifest | Duplicate legacy CLI application package | Incorrect identity | Removed directory & Cargo workspace entry | **RESOLVED / COMPLETED** |
| 14 | `apps/solidcraft-web` | Package manifest | Duplicate legacy web application package | Incorrect identity | Removed directory & Cargo workspace entry | **RESOLVED / COMPLETED** |
| 15 | `apps/solidcraft-quicklook` | Package manifest | Duplicate legacy OS thumbnail extension | Incorrect identity | Removed directory & Cargo workspace entry | **RESOLVED / COMPLETED** |
| 16 | `Cargo.toml` | Workspace package | Obsolete workspace author metadata | Incorrect identity | Updated to `authors = ["TANIT contributors"]` | **RESOLVED / COMPLETED** |
| 17 | `Cargo.toml` | Workspace package | Obsolete workspace repository URL | Incorrect identity | Updated repository URL to `https://github.com/Tanit-Engineering/TANIT` | **RESOLVED / COMPLETED** |
| 18 | `.github/workflows/release.yml` | Line 12 | Environment variable used legacy name | Critical | Renamed environment variable to `TANIT_VERSION` | **RESOLVED / COMPLETED** |
| 19 | `.github/workflows/release.yml` | Build step | Built legacy `solidcraft-cli` binary in release pipeline | Critical | Updated build & packaging targets to `tanit-cli` and `TANIT-*.AppImage` | **RESOLVED / COMPLETED** |
| 20 | `README.md` | Top title & text | Primary product landing page misidentified project | Outdated documentation | Rewritten as TANIT product overview & user guide | **RESOLVED / COMPLETED** |
| 21 | `CONTRIBUTING.md` | Top title & text | Contribution guide used legacy branding | Outdated documentation | Rewritten for TANIT development & ground rules | **RESOLVED / COMPLETED** |
| 22 | `ROADMAP.md` | Full document | Referenced SolidCraft milestones | Outdated documentation | Updated to TANIT product roadmap & milestones | **RESOLVED / COMPLETED** |
| 23 | `docs/architecture.md` | Section 1 | Architectural spec misidentified application | Outdated documentation | Updated to TANIT System Architecture spec | **RESOLVED / COMPLETED** |
| 24 | `xtask/src/skills.rs` | Line 23 | Skill validator enforced legacy skill names | Critical | Updated `LONG_SKILLS` array & checks to `tanit-*` | **RESOLVED / COMPLETED** |
| 25 | `solidcore/` | Whole directory | Vendored B-rep geometry engine facade & math | Legacy but necessary | Retained as inherited geometry kernel foundation | **RETAINED (Upstream Engine)** |
| 26 | `ATTRIBUTION.md` | Whole document | Licensing credits & legal attributions | Legacy but necessary | Retained for open source license compliance | **RETAINED (Attribution)** |
| 27 | `docs/compatibility.md` | Whole document | Format version history | Harmless | Retained as historical format design document | **RETAINED (Historical Doc)** |
| 28 | `crates/*` | Package names | 50+ library crates retain `solidcraft-` prefix | Uncertain / Retained | Retained as internal Rust implementation dependencies | **RETAINED (Internal Package)** |
