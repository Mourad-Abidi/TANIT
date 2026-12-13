<p align="center">
  <img src="assets/icons/tanit.png" width="96" height="96" alt="TANIT" />
</p>

<h1 align="center">TANIT</h1>

<p align="center">
  <strong>The Unified Engineering Suite.</strong><br />
  A modern engineering environment bringing mechanical design, simulation, electronics,
  manufacturing, scientific data analysis and version control together in one platform.
</p>

<p align="center">
  <strong>CAD · SIM · PCB · CAM · DATA · VC</strong>
</p>

<div align="center">

[![Download for Windows][badge-windows]][windows-download]
[![Download for Apple silicon Macs][badge-macos]][macos-download]
[![Download for Intel Macs][badge-macos-intel]][macos-intel-download]
[![Download for Linux][badge-linux]][linux-download]
[![Download Snap package][badge-snap]][snap-download]
[![Try it in your browser][badge-web]][web-app]

</div>

<p align="center">
  <a href="YOUR_TANIT_WEBSITE_URL">Website</a> ·
  <a href="YOUR_TANIT_DOWNLOAD_URL">Download</a> ·
  <a href="YOUR_TANIT_WEB_APP_URL">Try it in the browser</a> ·
  <a href="YOUR_TANIT_DOCUMENTATION_URL">Documentation</a> ·
  <a href="YOUR_TANIT_CI_URL"><img src="https://img.shields.io/badge/CI-Blacksmith-000000?logo=githubactions&logoColor=white" alt="CI powered by Blacksmith" /></a>
  <a href="YOUR_TANIT_DISCORD_URL">Discord</a> ·
  <a href="https://github.com/tangency-labs/solidcore">SolidCore</a>
</p>

<p align="center">
  <a href="YOUR_TANIT_CI_BADGE_URL"><img src="YOUR_TANIT_CI_BADGE_IMAGE_URL" alt="CI" /></a>
  <a href="YOUR_TANIT_LATEST_RELEASE_URL"><img src="YOUR_TANIT_RELEASE_BADGE_IMAGE_URL" alt="Latest release" /></a>
  <a href="https://img.shields.io/github/downloads/OWNER/REPOSITORY/total?label=downloads"><img src="https://img.shields.io/github/downloads/OWNER/REPOSITORY/total?label=downloads" alt="Total downloads" /></a>
  <a href="YOUR_TANIT_LICENSE_URL"><img src="https://img.shields.io/badge/licence-see%20repository%20licenses-blue" alt="Licence" /></a>
  <a href="YOUR_TANIT_DISCORD_URL"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord" /></a>
  <a href="YOUR_REMADE_LISTING_URL"><img src="https://img.shields.io/badge/Listed%20on-Remade-lightgrey" alt="Listed on Remade" /></a>
  <a href="https://github.com/OWNER/REPOSITORY/stargazers"><img src="https://img.shields.io/github/stars/OWNER/REPOSITORY?style=flat" alt="Stars" /></a>
</p>

---

## The Engineering Suite

<!-- Replace this placeholder with the main TANIT application screenshot or demo GIF. -->
<p align="center">
  <img src="docs/screenshots/tanit-overview.gif" width="100%" alt="TANIT — unified engineering application" />
</p>

<p align="center">
  <em>One modern graphical environment for the complete engineering workflow.</em>
</p>

TANIT is an open-source engineering suite being developed to bring six specialized disciplines into one coherent application. Its goal is to make mechanical design, simulation, electronics, manufacturing, scientific computing and engineering project management work together through a unified interface and shared application environment.

TANIT is built around the foundations of several engineering projects:

- **SolidCraft** — mechanical CAD and parametric 3D design.
- **FieldCraft** — simulation and numerical engineering analysis.
- **PCBCraft** — electronic design and PCB development.
- **CAMCraft** — computer-aided manufacturing.
- **GridCraft** — spreadsheet-oriented scientific and engineering data.
- **VersionControl** — engineering project history and revision management.

The six planned modules are presented through one TANIT identity:

| Module | Discipline | Current status |
|---|---|---|
| **CAD** | Mechanical design | **Implemented** |
| **SIM** | Simulation and analysis | In progress |
| **PCB** | Electronics design | In progress |
| **CAM** | Computer-aided manufacturing | In progress |
| **DATA** | Scientific computing and data analysis | In progress |
| **VC** | Version control | In progress |

Only CAD is currently implemented as a usable TANIT module. The other modules are part of the development roadmap and should not yet be considered complete or fully integrated.

## CAD — Mechanical Design

<badge>Implemented</badge>

The first implemented TANIT module is built upon SolidCraft and provides a modern graphical environment for parametric mechanical design.

- **Sketches and constraints:** lines, arcs, splines, text and more, solved by a constraint solver, with parameter-driven dimensions.
- **Features:** extrude, revolve, sweep, loft, fillet, chamfer, shell, draft, holes, threads, patterns, mirror, split and combine on an editable parametric timeline.
- **Parameters and configurations** with unit-aware expressions.
- **Assemblies** with joints, motion studies, contact sets, interference and mass properties.
- **Sheet metal** with flanges, hems, fold/unfold and flat patterns.
- **Plastic enclosure features.**
- **Materials and physical properties.**
- **Files:** STEP, IGES, 3MF, STL, OBJ and glTF in and out where supported, URDF export, and native TANIT project files as implemented.

The CAD module is the current foundation of TANIT. Its interface establishes the visual direction for the wider engineering suite.

## SIM — Simulation & Engineering Analysis

<badge color="warning">In progress</badge>

Planned simulation module based on FieldCraft.

The goal is to provide an engineering analysis environment connected to mechanical models created in CAD. Planned areas include geometry preparation, meshing, material definitions, loads, boundary conditions, solver workflows and result visualization.

## PCB — Electronics Design

<badge color="warning">In progress</badge>

Planned electronics module based on PCBCraft.

The goal is to bring schematic capture, electronic components, PCB layout, routing, design checks and board manufacturing preparation into the TANIT environment.

## CAM — Computer-Aided Manufacturing

<badge color="warning">In progress</badge>

Planned manufacturing module based on CAMCraft.

The goal is to support manufacturing preparation and production workflows, including machining operations, tools, toolpaths, machine configuration and verification.

## DATA — Scientific Computing & Data Analysis

<badge color="warning">In progress</badge>

Planned data module based on GridCraft, with a spreadsheet-oriented workflow for engineering and scientific work.

The intended direction includes:

- Spreadsheet cells, rows, columns and tables.
- Formulas and mathematical functions.
- Engineering calculations and structured datasets.
- Charts, plots and data visualization.
- 2D and 3D scientific visualization.
- Importing, processing and exporting engineering data.
- Exploring simulation and experimental results.

DATA is intended to combine the familiar flexibility of spreadsheet software with tools useful for engineering and scientific analysis.

## VC — Version Control

<badge color="warning">In progress</badge>

Planned engineering version-control module.

The goal is to make project history and revision management part of the engineering workflow, with planned capabilities such as change tracking, revision comparison, branching, merging, history and project restoration.

## One Unified Engineering Environment

TANIT is intended to be one application, not a collection of unrelated applications sharing a name.

### A modern, consistent GUI

- A unified application shell and module navigation.
- A polished, professional engineering interface.
- Consistent toolbars, ribbons, panels and workspaces.
- Shared visual language and reusable interface components.
- Centralized settings and preferences.
- Consistent dialogs and property panels.
- Light and dark themes.
- Consistent viewport interaction and navigation.

### Connected engineering workflows

The long-term objective is to connect engineering information across modules. For example, a mechanical model created in CAD should be usable in SIM for analysis, with relevant geometry and engineering properties carried across the workflow. Results should be available for exploration in DATA, while CAM and VC should support manufacturing preparation and project revision management.

These are architectural goals, not claims that all cross-module workflows are already implemented.

## Screenshots

<!-- Add real screenshots as each module becomes available. -->

### TANIT — Main Application

![TANIT main application](docs/screenshots/Screenshot_20261213_194329.png)

### CAD — Mechanical Design

![TANIT CAD workspace](docs/screenshots/tanit-cad.png)

<!-- SIM, PCB, CAM, DATA and VC screenshots can be added when those modules are implemented. -->

## Build from Source

TANIT is developed using a native, performance-oriented software architecture.

The repository's build instructions describe the required toolchain, dependencies, platform-specific setup and available build targets.

See [the building guide](docs/building.md) for instructions.

Example commands from the current SolidCraft-based foundation (confirm package names against the TANIT workspace before using):

```sh
cargo run --release -p solidcraft -- --sample
cargo run --release -p solidcraft-cli -- commands
cargo xtask ci
```

## AI Agents & Automation

The SolidCraft foundation includes a Model Context Protocol (MCP) interface through `solidcraft-cli mcp`. TANIT's AI-assisted engineering and automation capabilities will depend on the interfaces retained and integrated into the TANIT application.

For the current foundation's MCP setup and available tools, see the relevant MCP documentation in the repository. Do not assume that every planned TANIT module is already exposed through MCP.

## Scripts & Command Interfaces

The SolidCraft foundation supports command-driven design workflows through its CLI and JSON command scripts. TANIT will document the command interfaces available in its integrated application as the architecture develops.

See the existing script and command documentation for the current CAD foundation.

## Development Roadmap

TANIT is under active development. CAD is the first implemented module; SIM, PCB, CAM, DATA and VC are in progress.

The roadmap is to develop the modules progressively while building the shared application infrastructure needed for a consistent interface, project management and cross-module engineering workflows.

Module status will be updated as functionality is implemented and validated.

## Contributing

Contributions are welcome. Engineers, developers, researchers, students and open-source contributors can help improve TANIT.

See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, contribution requirements and project guidelines. Current work and planned improvements are tracked in the repository's issues and roadmap.

## Sponsors

TANIT values the infrastructure and services that support open-source engineering development.

If TANIT's CI uses Blacksmith, acknowledge its CI sponsorship here:

[![CI powered by Blacksmith](docs/sponsors/blacksmith-ci-powered.png)](https://www.blacksmith.sh)

## Disclaimer

TANIT is an independent engineering software project. It is not affiliated with, sponsored by or endorsed by Autodesk, Dassault Systèmes, PTC, Siemens, Microsoft or any other commercial engineering software vendor.

Third-party product names and trademarks belong to their respective owners and are used only to describe technologies, compatibility or project origins.

## Licence & Third-Party Notices

TANIT combines or builds upon multiple software projects. The licence of the original SolidCraft repository must not be assumed to cover every integrated component, dependency, icon, brand asset or other third-party contribution.

Each component retains its applicable licence, attribution and notice requirements. Consult the repository's `LICENSE`, `NOTICE`, `ATTRIBUTION` and third-party licence files before redistributing builds or assets.

TANIT branding, logos, application icons and newly created artwork should have their own clearly documented licensing terms.

---

<p align="center">
  <strong>TANIT</strong><br />
  The Unified Engineering Suite
</p>

<p align="center">
  CAD · SIM · PCB · CAM · DATA · VC
</p>

<p align="center">
  <em>One Platform. Every Engineering Discipline.</em>
</p>

[badge-windows]: https://img.shields.io/badge/Windows-Download-0078D6?style=for-the-badge&logo=windows&logoColor=white
[badge-macos]: https://img.shields.io/badge/macOS-Apple_Silicon-333333?style=for-the-badge&logo=apple&logoColor=white
[badge-macos-intel]: https://img.shields.io/badge/macOS-Intel-333333?style=for-the-badge&logo=apple&logoColor=white
[badge-linux]: https://img.shields.io/badge/Linux-AppImage-E95420?style=for-the-badge&logo=linux&logoColor=white
[badge-snap]: https://img.shields.io/badge/Snap-Download-82BEA0?style=for-the-badge&logo=snapcraft&logoColor=white
[badge-web]: https://img.shields.io/badge/Web-Try_in_browser-2EA44F?style=for-the-badge&logo=googlechrome&logoColor=white

[windows-download]: YOUR_WINDOWS_DOWNLOAD_URL
[macos-download]: YOUR_MAC_ARM_DOWNLOAD_URL
[macos-intel-download]: YOUR_MAC_INTEL_DOWNLOAD_URL
[linux-download]: YOUR_LINUX_DOWNLOAD_URL
[snap-download]: YOUR_SNAP_DOWNLOAD_URL
[web-app]: YOUR_TANIT_WEB_APP_URL
