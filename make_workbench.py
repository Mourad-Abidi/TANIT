import csv
import json
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_icons_dir = root / "crates/look/icons/tanit"
index_csv = tanit_icons_dir / "index.csv"

icons = []
missing_count = 0

with open(index_csv, encoding="utf-8") as f:
    reader = csv.reader(f)
    next(reader, None)
    for row in reader:
        if not row:
            continue
        rel_path = row[0].strip()
        name = row[1].strip()
        old_key = row[2].strip() if len(row) > 2 else ""
        icon_id = old_key if old_key and old_key != "-" else Path(rel_path).stem

        svg_file = tanit_icons_dir / rel_path
        svg_content = ""
        if svg_file.is_file():
            try:
                svg_content = svg_file.read_text(encoding="utf-8").strip()
            except Exception:
                svg_content = '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="#ca473d"/></svg>'
                missing_count += 1
        else:
            svg_content = '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" fill="#bd750d"/></svg>'
            missing_count += 1

        icons.append({"id": icon_id, "name": name, "path": rel_path, "svg": svg_content})

print(f"Loaded {len(icons)} icons ({missing_count} missing/fallback).")

js_icons = json.dumps(icons, ensure_ascii=False)
num_icons = len(icons)

html_template = """<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>TANIT — Complete Icon & Palette Replacement Workbench (NUM_ICONS Icons)</title>
    <style>
        :root {
            --bg-color: #0f172a;
            --card-bg: #1e293b;
            --border-color: #334155;
            --text-color: #f8fafc;
            --text-muted: #94a3b8;
            --accent-color: #38bdf8;
            --accent-hover: #0284c7;
            --success-color: #4ade80;
            --warning-color: #fbbf24;
            --note-bg: #1e1b4b;
            --note-border: #6366f1;
            --table-header-bg: #0f172a;
            --input-bg: #0f172a;
        }
        [data-theme="light"] {
            --bg-color: #f8fafc;
            --card-bg: #ffffff;
            --border-color: #e2e8f0;
            --text-color: #0f172a;
            --text-muted: #64748b;
            --accent-color: #0284c7;
            --accent-hover: #0369a1;
            --success-color: #16a34a;
            --warning-color: #d97706;
            --note-bg: #eff6ff;
            --note-border: #3b82f6;
            --table-header-bg: #f1f5f9;
            --input-bg: #f8fafc;
        }
        * { box-sizing: border-box; margin: 0; padding: 0; }
        body { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif; background-color: var(--bg-color); color: var(--text-color); line-height: 1.5; padding: 24px; transition: background-color 0.2s, color 0.2s; }
        header { max-width: 1400px; margin: 0 auto 24px auto; }
        .header-top { display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px; flex-wrap: wrap; gap: 16px; }
        h1 { font-size: 1.75rem; font-weight: 700; color: var(--accent-color); display: flex; align-items: center; gap: 12px; }
        .badge { background: var(--accent-color); color: #000; font-size: 0.75rem; font-weight: 700; padding: 4px 8px; border-radius: 12px; text-transform: uppercase; }
        .actions-bar { display: flex; gap: 12px; align-items: center; }
        .theme-toggle, .btn-export { background: var(--card-bg); border: 1px solid var(--border-color); color: var(--text-color); padding: 8px 16px; border-radius: 8px; cursor: pointer; font-weight: 600; display: flex; align-items: center; gap: 8px; transition: all 0.2s; }
        .btn-export { background: var(--accent-color); color: #0f172a; border-color: var(--accent-color); }
        .btn-export:hover { background: var(--accent-hover); }
        .theme-toggle:hover { border-color: var(--accent-color); }
        .workbench-notice { max-width: 1400px; margin: 0 auto 24px auto; background: var(--note-bg); border-left: 4px solid var(--note-border); padding: 20px; border-radius: 8px; box-shadow: 0 4px 6px -1px rgba(0,0,0,0.1); }
        .workbench-notice h3 { font-size: 1.1rem; color: var(--accent-color); margin-bottom: 8px; }
        .workbench-notice p { font-size: 0.92rem; color: var(--text-color); margin-bottom: 6px; }
        .controls-bar { max-width: 1400px; margin: 0 auto 20px auto; display: flex; gap: 16px; flex-wrap: wrap; align-items: center; justify-content: space-between; background: var(--card-bg); padding: 16px; border-radius: 12px; border: 1px solid var(--border-color); }
        .search-box { flex: 1; min-width: 280px; }
        .search-box input { width: 100%; padding: 10px 16px; border-radius: 8px; border: 1px solid var(--border-color); background: var(--input-bg); color: var(--text-color); font-size: 0.95rem; outline: none; }
        .search-box input:focus { border-color: var(--accent-color); }
        .stats-counter { font-size: 0.9rem; color: var(--text-muted); font-weight: 600; }
        .table-container { max-width: 1400px; margin: 0 auto 40px auto; background: var(--card-bg); border-radius: 12px; border: 1px solid var(--border-color); overflow: hidden; box-shadow: 0 10px 15px -3px rgba(0,0,0,0.1); }
        table { width: 100%; border-collapse: collapse; text-align: left; }
        th { background: var(--table-header-bg); padding: 14px 16px; font-size: 0.85rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); border-bottom: 1px solid var(--border-color); position: sticky; top: 0; z-index: 10; }
        td { padding: 16px; border-bottom: 1px solid var(--border-color); vertical-align: middle; font-size: 0.9rem; }
        tr:hover { background: rgba(255,255,255,0.02); }
        .col-left { width: 50%; }
        .col-right { width: 50%; border-left: 1px solid var(--border-color); background: rgba(0,0,0,0.15); }
        .icon-meta { font-family: monospace; font-size: 0.85rem; color: var(--accent-color); font-weight: 700; margin-bottom: 4px; }
        .icon-subpath { font-size: 0.75rem; color: var(--text-muted); word-break: break-all; }

        /* Preview container preserves original SVG fills, strokes, and colors */
        .preview-box { width: 56px; height: 56px; border-radius: 6px; border: 1px solid var(--border-color); background: #1e293b; display: flex; align-items: center; justify-content: center; overflow: hidden; flex-shrink: 0; padding: 4px; color: var(--text-color); }
        .preview-box svg { width: 36px; height: 36px; max-width: 100%; max-height: 100%; display: block; }

        .svg-textarea { width: 100%; height: 60px; background: var(--input-bg); border: 1px solid var(--border-color); color: var(--text-color); font-family: monospace; font-size: 0.8rem; padding: 8px; border-radius: 6px; resize: vertical; outline: none; }
        .svg-textarea:focus { border-color: var(--accent-color); }
        .color-input { background: var(--input-bg); border: 1px solid var(--border-color); color: var(--text-color); padding: 8px 12px; border-radius: 6px; font-family: monospace; font-size: 0.9rem; width: 140px; }
        .color-swatch { width: 24px; height: 24px; border-radius: 4px; border: 1px solid var(--border-color); display: inline-block; vertical-align: middle; margin-right: 8px; }
        .section-heading { max-width: 1400px; margin: 40px auto 16px auto; font-size: 1.35rem; font-weight: 700; color: var(--accent-color); display: flex; align-items: center; gap: 10px; }
    </style>
</head>
<body>
    <header>
        <div class="header-top">
            <h1>TANIT Icon & Palette Replacement Workbench <span class="badge">NUM_ICONS Icons</span></h1>
            <div class="actions-bar">
                <button class="theme-toggle" onclick="toggleTheme()">🌓 Toggle Theme</button>
                <button class="btn-export" onclick="exportJSON()">📥 Export JSON Payload</button>
            </div>
        </div>
    </header>

    <div class="workbench-notice">
        <h3>Complete NUM_ICONS-Icon Workbench Instructions</h3>
        <p>• <strong>Left Column ([New Icon])</strong>: Your replacement slot. Paste replacement SVG markup here.</p>
        <p>• <strong>Right Column ([Old Icon])</strong>: The real, existing TANIT icon rendered directly from disk with preserved strokes and colors.</p>
    </div>

    <div class="controls-bar">
        <div class="search-box">
            <input type="text" id="global-search" placeholder="Search across all NUM_ICONS icons by path, name, or key..." oninput="filterContent()">
        </div>
        <div class="stats-counter" id="stats-counter">Showing NUM_ICONS icons</div>
    </div>

    <div class="section-heading">Part I — Icon Replacements ([old icon] | [new icon]) (NUM_ICONS Entries)</div>
    <div class="table-container">
        <table>
            <thead>
                <tr>
                    <th class="col-left">[New Icon] My Replacement Slot</th>
                    <th class="col-right">[Old Icon] Current TANIT Asset</th>
                </tr>
            </thead>
            <tbody id="icon-tbody"></tbody>
        </table>
    </div>

    <div class="section-heading">Part II — Palette Replacements ([old color] | [new color])</div>
    <div class="table-container">
        <table>
            <thead>
                <tr>
                    <th class="col-left">[New Color] Replacement HEX</th>
                    <th class="col-right">[Old Color] Current Token & HEX</th>
                </tr>
            </thead>
            <tbody id="palette-tbody"></tbody>
        </table>
    </div>

    <script>
        const icons = JS_ICONS_PLACEHOLDER;

        const palette = [
            { name: "ink", purpose: "Outlines and details drawn over a face", light: "#34465b", dark: "#1f2021" },
            { name: "line", purpose: "Line art sitting directly on UI background", light: "#34465b", dark: "#dbe4ee" },
            { name: "passive-1", purpose: "Passive geometry, lightest face", light: "#e2e8ef", dark: "#8da3c3" },
            { name: "passive-2", purpose: "Passive geometry, middle face", light: "#b8c3cf", dark: "#6d81a2" },
            { name: "passive-3", purpose: "Darkest passive face", light: "#8e9faf", dark: "#546782" },
            { name: "gap", purpose: "Erases earlier artwork to transparency", light: "#ffffff", dark: "#1e2530" },
            { name: "guide", purpose: "Construction and guide dots", light: "#6f879c", dark: "#8093a4" },
            { name: "active-1", purpose: "Changed/result geometry, palest face", light: "#b9ddf8", dark: "#4ea1dc" },
            { name: "active-2", purpose: "Changed/result geometry, middle face", light: "#328bd3", dark: "#3287d1" },
            { name: "active-3", purpose: "Strongest blue: strokes and accents", light: "#236ead", dark: "#2976b8" }
        ];

        function toggleTheme() {
            const html = document.documentElement;
            const current = html.getAttribute('data-theme');
            html.setAttribute('data-theme', current === 'dark' ? 'light' : 'dark');
        }

        function renderWorkbench() {
            const iconTbody = document.getElementById('icon-tbody');
            iconTbody.innerHTML = icons.map((icon, idx) => `
                <tr class="icon-row" data-id="${icon.id}" data-name="${icon.name}" data-path="${icon.path}">
                    <td class="col-left">
                        <div style="display: flex; gap: 12px; align-items: flex-start;">
                            <div class="preview-box" id="preview-${idx}"><span>Empty</span></div>
                            <div style="flex: 1;">
                                <textarea class="svg-textarea" placeholder="[New Icon] Paste replacement SVG markup here..." oninput="updatePreview(${idx}, this.value)"></textarea>
                            </div>
                        </div>
                    </td>
                    <td class="col-right">
                        <div style="display: flex; gap: 12px; align-items: center;">
                            <div class="preview-box">${icon.svg}</div>
                            <div>
                                <div class="icon-meta">${icon.id} — ${icon.name}</div>
                                <div class="icon-subpath">${icon.path}</div>
                            </div>
                        </div>
                    </td>
                </tr>
            `).join('');

            const paletteTbody = document.getElementById('palette-tbody');
            paletteTbody.innerHTML = palette.map((item, idx) => `
                <tr class="palette-row" data-name="${item.name}">
                    <td class="col-left">
                        <div style="display: flex; gap: 12px; align-items: center;">
                            <div>
                                <label style="font-size:11px; color:var(--text-muted);">New Light HEX:</label><br>
                                <input type="text" class="color-input" value="${item.light}" data-token="${item.name}" data-mode="light">
                            </div>
                            <div>
                                <label style="font-size:11px; color:var(--text-muted);">New Dark HEX:</label><br>
                                <input type="text" class="color-input" value="${item.dark}" data-token="${item.name}" data-mode="dark">
                            </div>
                        </div>
                    </td>
                    <td class="col-right">
                        <div>
                            <strong>${item.name}</strong><br>
                            <small style="color:var(--text-muted);">${item.purpose}</small><br>
                            <span class="color-swatch" style="background:${item.light}"></span>Light: <code>${item.light}</code> |
                            <span class="color-swatch" style="background:${item.dark}"></span>Dark: <code>${item.dark}</code>
                        </div>
                    </td>
                </tr>
            `).join('');
        }

        function updatePreview(idx, svgContent) {
            const preview = document.getElementById(`preview-${idx}`);
            if (svgContent.trim().startsWith('<svg')) {
                preview.innerHTML = svgContent;
            } else {
                preview.innerHTML = '<span>Empty</span>';
            }
        }

        function filterContent() {
            const query = document.getElementById('global-search').value.toLowerCase();
            let count = 0;
            document.querySelectorAll('.icon-row').forEach(row => {
                const id = row.getAttribute('data-id').toLowerCase();
                const name = row.getAttribute('data-name').toLowerCase();
                const path = row.getAttribute('data-path').toLowerCase();
                const match = id.includes(query) || name.includes(query) || path.includes(query);
                row.style.display = match ? '' : 'none';
                if (match) count++;
            });
            document.getElementById('stats-counter').textContent = `Showing ${count} icons matching query`;
        }

        function exportJSON() {
            const iconReplacements = [];
            document.querySelectorAll('.icon-row').forEach(row => {
                const id = row.getAttribute('data-id');
                const svg = row.querySelector('.svg-textarea').value;
                if (svg.trim()) {
                    iconReplacements.push({ id, replacement_svg: svg });
                }
            });

            const paletteModifications = [];
            document.querySelectorAll('.palette-row').forEach(row => {
                const name = row.getAttribute('data-name');
                const lightInput = row.querySelector('[data-mode="light"]');
                const darkInput = row.querySelector('[data-mode="dark"]');
                paletteModifications.push({
                    token_name: name,
                    light_hex: lightInput ? lightInput.value : '',
                    dark_hex: darkInput ? darkInput.value : ''
                });
            });

            const payload = {
                version: "1.0",
                exported_at: new Date().toISOString(),
                icon_replacements: iconReplacements,
                palette_modifications: paletteModifications
            };

            const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' });
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            a.href = url;
            a.download = 'tanit_migration_export.json';
            a.click();
        }

        window.onload = renderWorkbench;
    </script>
</body>
</html>
"""

html_content = html_template.replace("NUM_ICONS", str(num_icons)).replace("JS_ICONS_PLACEHOLDER", js_icons)
output_html = root / "TANIT_ICON_PALETTE_WORKBENCH.html"
output_html.write_text(html_content, encoding="utf-8")
print(f"Successfully generated {output_html} with {num_icons} embedded real icons.")
