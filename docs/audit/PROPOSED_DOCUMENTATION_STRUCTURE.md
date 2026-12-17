# Proposed TANIT Documentation Structure

## 1. Objectives

The current documentation tree contains a mixture of outdated SolidCraft guides, duplicate specifications, and ambiguous roadmap items. 

This document outlines a clean, authoritative documentation architecture for **TANIT** that prevents instruction drift and provides clear guidance for human contributors and AI agents.

---

## 2. Proposed Directory Tree

```
/ (Repository Root)
├── README.md                           # TANIT Product Overview, User Guide & Quickstart
├── AGENTS.md                           # Authoritative AI Agent Instructions & Skill Router
├── CLAUDE.md                           # Link to AGENTS.md for Claude
├── CONTRIBUTING.md                     # Contributor Workflow & Pull Request Rules
├── ROADMAP.md                          # TANIT Product Roadmap & Feature Milestones
├── ATTRIBUTION.md                      # Open Source Asset & Code Attributions
└── docs/                               # Core Technical Documentation
    ├── ARCHITECTURE.md                 # System Architecture (TANIT App + SolidCore Kernel)
    ├── DEVELOPMENT.md                  # Building, Running, Testing & Debugging TANIT
    ├── COMPATIBILITY.md                # Design File Formats & Migration History
    ├── audit/                          # Repository Audit & Transition Reports
    │   ├── EXECUTIVE_SUMMARY.md
    │   ├── FULL_REPOSITORY_AUDIT.md
    │   ├── SOLIDCRAFT_REFERENCE_INVENTORY.md
    │   ├── AI_AGENT_AUDIT.md
    │   ├── PROPOSED_DOCUMENTATION_STRUCTURE.md
    │   ├── REMEDIATION_ROADMAP.md
    │   ├── FILE_CLASSIFICATION.csv
    │   └── REPOSITORY_METRICS.md
    ├── design/                         # Functional & UI Feature Specifications
    │   ├── tanit-ui/
    │   ├── commands/
    │   └── formats/
    └── kernel/                         # Documentation for solidcore B-rep integration
        └── layers.md
```

---

## 3. Document Authority & Scope Guidelines

| Document | Primary Authority & Scope | Rules & Maintenance |
|---|---|---|
| `AGENTS.md` | Sole root instruction for AI coding assistants. | Must state project identity is TANIT. All skill paths must be validated by `xtask`. |
| `README.md` | Primary entry point for human users and developers. | Must describe TANIT features, build commands (`cargo run --package tanit`), and requirements. |
| `docs/ARCHITECTURE.md` | Technical system architecture. | Must clearly delineate between application layer (`apps/tanit`), feature crates (`crates/`), and kernel (`solidcore`). |
| `docs/DEVELOPMENT.md` | Step-by-step developer guide. | Contains exact build, test, and release commands (`cargo xtask ci`, `cargo build --package tanit-cli`). |
| `CONTRIBUTING.md` | Guidelines for code contribution and PR submission. | Defines coding style, crash safety rules, and PR template compliance. |

---

## 4. Upstream SolidCore Kernel Distinction Rules

To ensure clarity regarding inherited components:
- **TANIT** is the application being developed in this repository.
- **SolidCore** (`solidcore/`) is the vendored upstream B-rep geometry kernel. It is a technical foundation dependency.
- Technical documentation in `docs/kernel/` should refer to `solidcore` as the kernel, without confusing it with the overall application identity (**TANIT**).
