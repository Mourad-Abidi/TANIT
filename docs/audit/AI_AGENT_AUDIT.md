# TANIT AI Agent Instructions & Skills Audit

## 1. Executive Context

AI coding agents (Claude, Gemini, Cursor, Copilot) rely on structured rules files (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`) and skill definitions (`.agents/skills/` and `skills/`) to understand a codebase.

This audit evaluates how AI agents interpret the TANIT repository, identifies why agents currently experience severe ambiguity, and proposes a single authoritative instruction hierarchy.

---

## 2. Agent Instruction Disconnect Analysis

### Finding 1: Root Header Identity Contradiction
When an agent initializes, it reads `AGENTS.md` (or `CLAUDE.md` which imports `@AGENTS.md`). Line 1 of `AGENTS.md` states:
```markdown
# SolidCraft: instructions for agents
SolidCraft: clean-room Rust parametric CAD (sketch solver, timeline, B-rep, egui)...
Name: SolidCraft; old name: docs/compatibility.md.
```
**Impact:** AI agents immediately adopt "SolidCraft" as their primary identity context, assuming TANIT is either an alternate branch or an obsolete moniker.

### Finding 2: Broken Skill Router Table
`AGENTS.md` contains a "Hard rules" section and a "Skills router" table pointing to `.agents/skills/solidcraft-*` paths:
- `.agents/skills/solidcraft-packaging/SKILL.md` (Does not exist!)
- `.agents/skills/solidcraft-ground-rules/SKILL.md` (Does not exist!)
- `.agents/skills/solidcraft-commands/SKILL.md` (Does not exist!)
- `.agents/skills/solidcraft-layers/SKILL.md` (Does not exist!)
- `.agents/skills/solidcraft-repro-first/SKILL.md` (Does not exist!)
- `.agents/skills/solidcraft-contributing/SKILL.md` (Does not exist!)

**Root Cause:** The skills inside `.agents/skills/` were renamed from `solidcraft-*` to `tanit-*` (e.g., `tanit-packaging`), but `AGENTS.md` was never updated to reflect the new file paths.

### Finding 3: Split Skill Directory Branding
- `.agents/skills/` (Developer skills): Contains **21 skills**, all named `tanit-*` (`tanit-ui`, `tanit-commands`, `tanit-tests`, etc.).
- `skills/` (MCP / In-app skills): Contains **7 skills**, all named `solidcraft-*` (`solidcraft-modeling`, `solidcraft-editing`, `solidcraft-checking`, etc.).

**Impact:** Developer skills instruct the agent on TANIT workflows, while MCP modeling skills instruct the agent to build and edit "SolidCraft models", creating direct tactical contradictions.

### Finding 4: Enforcement Tooling Verification Lock
The repo uses `cargo xtask skills` to validate that skill files match `AGENTS.md`. In `xtask/src/skills.rs`:
```rust
const LONG_SKILLS: &[&str] = &["solidcraft-checking", "solidcraft-editing", "solidcraft-modeling", ...];
```
This hardcoded list expects `solidcraft-*` skill names in `skills/`, causing `cargo xtask skills` to fail or block if skills are renamed without updating `xtask`.

---

## 3. Skill Comparison Table

| Router Link in `AGENTS.md` | Actual File in `.agents/skills/` | Actual File in `skills/` | Status |
|---|---|---|---|
| `.agents/skills/solidcraft-contributing/SKILL.md` | `tanit-contributing/SKILL.md` | - | **Broken Link** |
| `.agents/skills/solidcraft-file-pr/SKILL.md` | `tanit-file-pr/SKILL.md` | - | **Broken Link** |
| `.agents/skills/solidcraft-full-stop/SKILL.md` | `tanit-full-stop/SKILL.md` | - | **Broken Link** |
| `.agents/skills/solidcraft-ground-rules/SKILL.md` | `tanit-ground-rules/SKILL.md` | - | **Broken Link** |
| `.agents/skills/solidcraft-commands/SKILL.md` | `tanit-commands/SKILL.md` | - | **Broken Link** |
| `.agents/skills/solidcraft-layers/SKILL.md` | `tanit-layers/SKILL.md` | - | **Broken Link** |
| `.agents/skills/solidcraft-ui/SKILL.md` | `tanit-ui/SKILL.md` | - | **Broken Link** |
| - | - | `skills/solidcraft-modeling/SKILL.md` | **Legacy Branding** |
| - | - | `skills/solidcraft-editing/SKILL.md` | **Legacy Branding** |
| - | - | `skills/solidcraft-checking/SKILL.md` | **Legacy Branding** |
| - | - | `skills/solidcraft-sheetmetal/SKILL.md` | **Legacy Branding** |

---

## 4. Proposed Authoritative AI Instruction Hierarchy

To eliminate agent confusion permanently, establish a clear 3-level hierarchy:

```mermaid
graph TD
    A["Level 1: Root Instruction (AGENTS.md / CLAUDE.md)<br>Authoritative TANIT Identity & Hard Rules"] --> B["Level 2: Task Skills (.agents/skills/tanit-* & skills/tanit-*)"]
    A --> C["Level 3: Architecture & Specs (docs/architecture.md & docs/design/)"]
    B --> D["Execution: Code Modification in apps/tanit & crates/"]
```

### Hierarchy Rules:
1. **Level 1 (Root Authority):** `AGENTS.md` defines the application identity exclusively as **TANIT**. It references `solidcore` as an upstream geometry kernel dependency.
2. **Level 2 (Skills Router):** All skill folders under `.agents/skills/` and `skills/` must be prefixed with `tanit-`. Router links in `AGENTS.md` must point directly to existing `tanit-*` files.
3. **Level 3 (Architecture Docs):** `docs/architecture.md` provides technical context, clearly delineating between the application layer (`apps/tanit`), feature crates (`crates/`), and the kernel (`solidcore`).
