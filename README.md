# TANIT

**TANIT** is a clean-room Rust parametric CAD application featuring an exact B-rep geometry kernel ([`solidcore`](solidcore/)), a feature timeline, a constraint sketch solver, and a modern `egui` user interface.

- **Desktop App:** [`apps/tanit`](apps/tanit) (native Linux, macOS, Windows)
- **Headless CLI & AI MCP:** [`apps/tanit-cli`](apps/tanit-cli) (automation, snapshots, scripts, MCP server)
- **Web App:** [`apps/tanit-web`](apps/tanit-web) (WebAssembly)

---

## Getting Started

### Prerequisites
- **Rust:** 1.85+ (Edition 2024)
- **Dependencies (Linux):** `libwayland-dev`, `libx11-dev`, `libasound2-dev`, `build-essential`

### Building & Running

#### 1. Desktop Application
```bash
cargo run --package tanit
```

#### 2. Headless CLI
```bash
cargo run --package tanit-cli -- --help
```

#### 3. MCP Server (AI Integration)
```bash
cargo run --package tanit-cli -- mcp
```

#### 4. WebAssembly Build
```bash
cargo xtask wasm
```

---

## Architecture & Development

TANIT is built using a clean-room modular Rust architecture:

- **Application Layer ([`apps/`](apps/)):**
  - `apps/tanit`: Primary desktop GUI composition root.
  - `apps/tanit-cli`: Headless CLI runner, snapshot renderer, MCP RPC server.
  - `apps/tanit-web`: WebAssembly landing and browser engine.
  - `apps/tanit-quicklook`: OS thumbnail and preview extensions.
- **Engine & Feature Crates ([`crates/`](crates/)):**
  - `crates/engine`: Command processing, timeline history, selection, parameter expressions.
  - `crates/sketch`: Constraint sketch solver and profile engine.
  - `crates/ui-egui`: Material/theme design tokens, viewport panels, ribbons, dialogs.
  - `crates/feature-*`: Sheet metal, frames, holes, plastic features, CAM toolpaths.
- **Geometry Kernel ([`solidcore/`](solidcore/)):**
  - Vendored B-rep CAD kernel handling exact geometry, NURBS, topology, boolean operations, and tessellation.

For full architectural details, see [docs/architecture.md](docs/architecture.md).

---

## Documentation & AI Agent Instructions

- **AI Agent Entrypoint:** [AGENTS.md](AGENTS.md) (authoritative rules & skill router).
- **Contributing Guidelines:** [CONTRIBUTING.md](CONTRIBUTING.md).
- **Product Roadmap:** [ROADMAP.md](ROADMAP.md).
- **Attributions & Licensing:** [ATTRIBUTION.md](ATTRIBUTION.md).
- **Audit Reports:** [docs/audit/](docs/audit/).

---

## License

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
