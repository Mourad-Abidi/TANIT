# TANIT Repository Audit — Executive Summary

## 1. Overview & Context

This executive summary delivers the high-level findings of a comprehensive repository-wide audit conducted on **TANIT**. 

TANIT originated as a fork/evolution of the **SolidCraft** project—a clean-room Rust parametric CAD application utilizing a custom sketch solver, timeline, B-rep geometry kernel (), and  UI. While TANIT is intended to operate as a completely independent application with its own identity, design vision, architecture, and developer workflow, the repository currently exists in a **split identity state**.

The audit revealed extensive lingering references, duplicate application targets, broken AI skill router links, and contradictory documentation that create severe ambiguity for developers and AI coding agents.

---

## 2. Quantitative Key Metrics

Across the entire repository (19,998 total files scanned):

- **SolidCraft References:** **91,360 occurrences** across **6,734 files**.
- **TANIT References:** **5,378 occurrences** across **168 files**.
- **Application Targets:** Parallel application roots exist in  ( vs ,  vs ,  vs ,  vs ).
- **Crate Naming:** **50+ library crates** in  retain  prefixes (e.g. , , ).
- **AI Instructions:** Root  explicitly identifies the app as **SolidCraft** and points to broken  paths, while  contains  skills and  contains legacy  skills.

---

## 3. Primary Identity & Architectural Issues

### A. AI Agent Instruction Disconnect (Highest Risk)
The primary entry point for AI coding agents () states:  and . It routes agents to non-existent skill paths such as  and . In reality, the skill files in  were partially renamed to  (e.g. ), while the MCP skills under  remain named  (e.g. ). This causes AI agents to act as if they are maintaining SolidCraft rather than building TANIT.

### B. Parallel Application Root Duality
The repository contains duplicate application crates:
-  vs 
-  vs 
-  vs 
-  vs 

Both sets of applications share ~98% identical Rust source code, differing only in title strings, environment variable lookups ( vs ), and dependency declarations.

### C. Build & CI Pipeline Ambiguity
GitHub Actions () and build tasks in  still reference  and produce release binaries for both  and . The root  includes both application suites as workspace members.

### D. Documentation Contradictions
Root documentation (, , ) and technical guides in  heavily reference SolidCraft workflows, repositories, branding, and URLs (), creating confusion for human contributors and AI context windows.

---

## 4. Key Recommendations

1. **Establish Single Authoritative Identity (P0):** Update , , , and  to state unambiguously that TANIT is the sole development target of this repository.
2. **Fix AI Skill Router (P0):** Update all skill links in  to point to . Harmonize the MCP skills in  under  identifiers.
3. **Deprecate & Remove Legacy App Targets (P1):** Remove or archive , , , and  from  workspace members. Retain  as the sole application suite.
4. **Clarify Upstream Kernel Boundaries (P1):** Maintain  as the vendored upstream B-rep geometry kernel, documenting clearly that  is an inherited engine component, not the application identity.
5. **Align CI/CD & Build Infrastructure (P1):** Clean up  tasks and  so that build, test, and release targets strictly produce TANIT artifacts.
6. **Plan Systematic Crate Prefix Rename (P2):** Transition internal workspace library crate prefixes from  to  or  across .

---

## 5. Audit Deliverables Index

The following full audit reports are located in :

| Document | Purpose |
|---|---|
|  | High-level findings, quantitative summary, and strategic direction (this document). |
|  | Exhaustive investigation across Identity, Docs, AI Instructions, Codebase, and CI/CD. |
|  | Categorized itemized inventory of all SolidCraft references with file paths and line ranges. |
|  | In-depth audit of AI instructions, skills routing,  verification, and proposed hierarchy. |
|  | Recommended clean documentation tree and authority guidelines. |
|  | Prioritized remediation plan (P0 through P3) with risk analysis and execution steps. |
|  | CSV dataset classifying key repository files, status, and recommendations. |
|  | Detailed numerical counts, statistics, and category metrics tables. |
