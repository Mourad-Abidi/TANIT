# TANIT Repository Audit Metrics & Statistics

## 1. Overview Statistics

This report presents quantitative metrics gathered from an automated scan across the **19,998 files** in the TANIT repository.

- **Total Repository Files Scanned:** **19,998**
- **Files Containing `SolidCraft` / `solidcraft`:** **6,734 files** (**91,360 total occurrences**)
- **Files Containing `TANIT` / `tanit`:** **168 files** (**5,378 total occurrences**)

---

## 2. Directory Category Metrics Breakdown Table

| Directory / Category | Total Files | SC Files | SC Occurrences | TANIT Files | TANIT Occurrences | Primary Identity Status |
|---|---|---|---|---|---|---|
| Root Instructions & Config | 6 | 3 | 137 | 2 | 3 | **SolidCraft Header & Broken Links** |
| Root Documentation | 4 | 4 | 3,170 | 2 | 1,414 | **SolidCraft Dominant** |
| Documentation (`docs/`) | 755 | 278 | 8,612 | 28 | 1,589 | **SolidCraft Dominant** |
| Agent Skills (`.agents/skills`) | 24 | 1 | 4 | 22 | 228 | **TANIT Migrated** |
| Agent Skills (`skills/`) | 22 | 20 | 193 | 0 | 0 | **SolidCraft Legacy** |
| Applications (`apps/`) | 337 | 265 | 4,795 | 24 | 208 | **Parallel Dual Targets** |
| Library Crates (`crates/`) | 6,859 | 3,192 | 46,571 | 41 | 528 | **SolidCraft Prefix Dominant** |
| Geometry Kernel (`solidcore/`) | 6,831 | 1,887 | 6,540 | 0 | 0 | **Upstream Foundation** |
| Build & Tools (`xtask/`, `tools/`) | 348 | 100 | 931 | 9 | 23 | **SolidCraft Build Routines** |
| Assets & Resources (`assets/`, `attribution/`) | 583 | 165 | 5,695 | 21 | 855 | **Mixed Branding** |
| CI/CD Pipelines (`.github/`) | 18 | 7 | 53 | 3 | 50 | **Dual Target Pipelines** |

---

## 3. High-Impact Identity Metric Summary

```openui-lang
root = Card([header, chart, table])
header = CardHeader("Repository Reference Distribution", "SolidCraft vs TANIT Occurrence Comparison")
chart = BarChartCondensed(["Root Docs", "docs/", ".agents/skills", "skills/", "apps/", "crates/", "solidcore/"], [Series("SolidCraft Matches", [3170, 8612, 4, 193, 4795, 46571, 6540]), Series("TANIT Matches", [1414, 1589, 228, 0, 208, 528, 0])])
table = Table([Col("Category", ["Root Instructions", "Root Docs", "docs/", "skills/ (MCP)", "apps/", "crates/"]), Col("SolidCraft Occurrences", [137, 3170, 8612, 193, 4795, 46571], "number"), Col("TANIT Occurrences", [3, 1414, 1589, 0, 208, 528], "number")])
```

---

## 4. Key Takeaways

1. **`.agents/skills/` is 90%+ migrated:** All 21 skill subdirectories in `.agents/skills/` use `tanit-*` names and content.
2. **`AGENTS.md` and `skills/` lag behind:** `AGENTS.md` still points to `.agents/skills/solidcraft-*` and `skills/` retains 7 `solidcraft-*` skills.
3. **`apps/` contains 100% duplicate application suites:** `apps/solidcraft*` accounts for 4,795 SolidCraft occurrences in `apps/`. Removing `apps/solidcraft*` immediately removes over 4,700 legacy references.
4. **`crates/` holds the majority of occurrences (46,571):** These are internal Rust crate prefixes (`solidcraft-*`) and module names.
5. **`solidcore/` (6,540 occurrences) represents the upstream engine:** `solidcore` is the B-rep kernel facade and should remain as an inherited component.
