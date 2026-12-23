# TANIT Icon & Palette Replacement Workbench

Welcome to the TANIT Icon & Palette Replacement Workbench. This self-contained environment allows you to visually inspect all application icons and color palette roles, provide replacement SVGs, adjust color tokens, and export a structured JSON migration payload.

## Quick Start

1. Open `TANIT_ICON_PALETTE_WORKBENCH.html` in any modern web browser.
2. **Icons Tab**: Browse through runtime icon IDs. View the current icon representation and paste, upload, or drop replacement SVG markup into the target slot.
3. **Palette Tab**: Review and modify light/dark/semantic color roles using live color pickers and HEX inputs.
4. **Export**: Click **Generate Migration JSON** to download `tanit_migration_export.json` containing all your modifications.
5. Return the exported JSON or completed HTML to the assistant to execute the automated Python mass migration.

## Features
- **Live Preview**: Instantly preview pasted or dropped SVGs.
- **Search & Filter**: Filter icons by ID or category.
- **Validation**: Built-in validation ensures valid SVG syntax and HEX color formatting prior to export.
- **No Dependencies**: Runs entirely client-side with zero external network requests or local storage requirements.
