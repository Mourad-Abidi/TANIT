# TANIT System Architecture

**TANIT** is a clean-room Rust parametric CAD application built using a modular architecture comprising the application layer, feature library crates, and an exact B-rep geometry kernel (`solidcore`).

---

## 1. High-Level Architecture Diagram

```
┌────────────────────────────────────────────────────────────────────────┐
│                          TANIT Application Layer                       │
│     apps/tanit (Desktop GUI) │ apps/tanit-cli (CLI & MCP) │ apps/tanit-web │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │
┌───────────────────────────────────▼────────────────────────────────────┐
│                           Engine & UI Layer                            │
│    crates/engine (Commands/Timeline) │ crates/ui-egui (Theme/Panels)   │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │
┌───────────────────────────────────▼────────────────────────────────────┐
│                            Feature Crates                              │
│  crates/sketch (Solver) │ crates/feature-sheet-metal │ crates/feature-*  │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │
┌───────────────────────────────────▼────────────────────────────────────┐
│                        Geometry Kernel (solidcore)                     │
│  solidcore/crates/solidcore (Facade) │ solidcore-ops │ solidcore-tess  │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Layer Responsibilities

### Application Layer (`apps/`)
- **`apps/tanit`:** The primary desktop application entry point built on `eframe` and `egui`.
- **`apps/tanit-cli`:** Headless CLI runner supporting command execution, snapshot rendering, integration tests, and the MCP JSON-RPC 2.0 server over stdio.
- **`apps/tanit-web`:** WebAssembly web application target compiled with Trunk.
- **`apps/tanit-quicklook`:** Operating system thumbnail generator and QuickLook extension for design files.

### Engine & UI Layer (`crates/`)
- **`crates/engine`:** Manages the command registry, timeline execution, body management, user parameters, and undo/redo history.
- **`crates/sketch`:** 2D constraint sketch solver, sketch entities, dimensions, and profile extraction.
- **`crates/ui-egui`:** Material design tokens, egui widgets, panel layouts, viewport navigation, and ribbons.

### Geometry Kernel (`solidcore/`)
- `solidcore` is the vendored upstream B-rep geometry engine facade.
- Manages exact NURBS curves and surfaces, B-rep topology (bodies, shells, faces, loops, edges, vertices), boolean ops, offset surfaces, fillets, and meshing (`solidcore-tess`).

---

## 3. Command & State Architecture

Every user or MCP action in TANIT is executed as an **Engine Command**:
1. Action input parameters are validated against JSON schemas.
2. The command is recorded in the timeline history.
3. The command executes operations against `solidcore`.
4. Topology changes update the viewport display mesh (`solidcore-tess`).
