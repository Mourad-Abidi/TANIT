# TANIT Authoritative AI Instruction Hierarchy

## 1. Overview & Core Objective

To eliminate AI coding agent ambiguity and prevent agents from targeting legacy SolidCraft applications or commercial CAD references, this document defines a strict **3-Level Instruction Hierarchy**.

---

## 2. The 3-Level Instruction Hierarchy

```
Level 1: Root Authority
├── AGENTS.md (Primary prompt & hard rules; states identity is TANIT)
├── CLAUDE.md (Imports @AGENTS.md)
└── GEMINI.md (Imports @AGENTS.md)
        │
        ▼
Level 2: Skill Modules & Router
├── .agents/skills/tanit-* (21 Developer skills: tanit-ui, tanit-commands, etc.)
└── skills/tanit-*        (7 MCP/In-app skills: tanit-modeling, tanit-editing, etc.)
        │
        ▼
Level 3: Architectural Specifications
├── docs/architecture.md (System architecture: TANIT App + solidcore kernel)
└── docs/design/        (Feature & UI specifications)
```

---

## 3. Level Rules & Responsibilities

### Level 1: Root Authority (`AGENTS.md`)
- **Single Source of Truth:** `AGENTS.md` is the primary entrypoint for all AI coding agents.
- **Identity Statement:** Must explicitly state: `# TANIT: instructions for agents`.
- **Primary Development Target:** `apps/tanit` (Desktop), `apps/tanit-cli` (CLI), `apps/tanit-web` (Web).
- **Hard Rules Enforcement:** Links directly to `.agents/skills/tanit-*` files.
- **Skill Router Table:** Lists every skill in `.agents/skills/` and `skills/` with exact relative path routing.

### Level 2: Skill Modules (`.agents/skills/tanit-*` and `skills/tanit-*`)
- **Naming Rule:** Every skill folder and `name` attribute in `SKILL.md` must be prefixed with `tanit-`.
- **Developer Skills (`.agents/skills/`):** Guide agents on code layout, crash safety, command schemas, egui UI, and PR creation.
- **MCP / In-App Skills (`skills/`):** Guide agents on building parts, editing designs, checking models, and handling sheet metal via MCP. All references must refer to "TANIT designs" and "TANIT models".

### Level 3: Architectural Specifications (`docs/architecture.md`)
- **Technical Delineation:** Defines the application layer (`apps/tanit*`), feature crates (`crates/`), and vendored geometry kernel (`solidcore/`).
- **Upstream Kernel Boundary:** Explicitly clarifies that `solidcore` is the inherited B-rep engine foundation, not the application identity.

---

## 4. Conflict Elimination & Guardrails

1. **Zero Broken Links:** All skill paths in `AGENTS.md` must be validated automatically via `cargo xtask skills`.
2. **No Commercial CAD References:** Agents must never copy, inspect, or drive commercial CAD software or GPL code.
3. **Hostile Input Protection:** Agents must write safe Rust code using `Result` without `unwrap()`, `expect()`, or `panic!` outside tests.
