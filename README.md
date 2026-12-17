# TANIT

**TANIT** is a clean-room Rust parametric CAD application featuring an exact B-rep geometry kernel ([`solidcore`](solidcore/)), a feature timeline, a constraint sketch solver, and a modern `egui` user interface.

- **Desktop App:** [`apps/tanit`](apps/tanit) (native Linux, macOS, Windows)
- **Headless CLI & AI MCP:** [`apps/tanit-cli`](apps/tanit-cli) (automation, snapshots, scripts, MCP server)
- **Web App:** [`apps/tanit-web`](apps/tanit-web) (WebAssembly)

---

## Release Versioning & Downloads

TANIT uses a unified **NATO phonetic alphabet** versioning scheme (`Alpha` → `Bravo` → ... → `Zulu`) with weekly release iterations (`.0` major, `.5` intermediate):

| Release Tier | Designation | Classification | Description | Link |
|---|---|---|---|---|
| **Latest Stable Release** | `vX1.0` (e.g. `vAlpha1.0`) | `STABLE` | Production-ready milestone release | [Download Latest Stable](https://github.com/Tanit-Engineering/TANIT/releases/tag/stable) |
| **Latest Release** | `vX.Y` (e.g. `vAlpha1.5`) | `UNSTABLE` | Weekly experimental & feature build | [Download Latest Release](https://github.com/Tanit-Engineering/TANIT/releases/latest) |

> [!WARNING]
> **UNSTABLE RELEASES ARE NOT INTENDED FOR PRODUCTION USE.**
> Weekly experimental releases (`.5` and non-`1.0` iterations) contain bleeding-edge features and active development changes. Bugs, crashes, incomplete features, and breaking changes may occur. For production environments, always use the **Latest Stable Release** (`vX1.0`).

For complete details on TANIT's release schedule, NATO generations, and stability policy, see [VERSIONING.md](VERSIONING.md).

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
- **Release & Versioning System:** [VERSIONING.md](VERSIONING.md).
- **Contributing Guidelines:** [CONTRIBUTING.md](CONTRIBUTING.md).
- **Product Roadmap:** [ROADMAP.md](ROADMAP.md).
- **Attributions & Licensing:** [ATTRIBUTION.md](ATTRIBUTION.md).
- **Audit Reports:** [docs/audit/](docs/audit/).

---

## License

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
