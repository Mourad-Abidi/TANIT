import glob
import os
import html
import json

def get_all_icons():
    files = sorted(glob.glob("crates/look/icons/design/svg/**/*.svg", recursive=True) + glob.glob("assets/icons/**/*.svg", recursive=True))
    icon_data = []
    for idx, path in enumerate(files, 1):
        rel_path = os.path.relpath(path, ".")
        icon_id = os.path.splitext(os.path.basename(path))[0]
        
        # Categorize
        if "crates/look/icons/design/svg/flat" in path:
            category = "Flat Navigation & App Controls"
            cat_key = "flat"
        elif "crates/look/icons/design/svg/model" in path:
            category = "3D Model & Feature Icons"
            cat_key = "model"
        elif "crates/look/icons/design/svg/small" in path:
            category = "Small Optical Variants (16px)"
            cat_key = "small"
        elif "crates/look/icons/design/svg/workspace" in path:
            category = "Workspace Marks"
            cat_key = "workspace"
        elif "assets/icons/documents" in path:
            category = "Document Type Icons"
            cat_key = "documents"
        elif "assets/icons/app" in path:
            category = "App Branding Icons"
            cat_key = "app"
        elif "assets/icons/ui/design/svg/help" in path:
            category = "Help / Tutorial Illustrations"
            cat_key = "help"
        else:
            category = "Other Assets"
            cat_key = "other"
            
        with open(path, "r", encoding="utf-8") as f:
            svg_content = f.read().strip()
            
        icon_data.append({
            "index": idx,
            "id": icon_id,
            "path": rel_path,
            "category": category,
            "cat_key": cat_key,
            "svg": svg_content
        })
    return icon_data

icons = get_all_icons()
print(f"Loaded {len(icons)} icons.")

# Generate HTML
html_content = f"""<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>TANIT - Complete Icon Pack Migration Guide (100% Coverage - 602 Icons)</title>
    <style>
        :root {{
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
        }}

        [data-theme="light"] {{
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
        }}

        * {{
            box-sizing: border-box;
            margin: 0;
            padding: 0;
        }}

        body {{
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
            background-color: var(--bg-color);
            color: var(--text-color);
            line-height: 1.5;
            padding: 24px;
            transition: background-color 0.2s, color 0.2s;
        }}

        header {{
            max-width: 1400px;
            margin: 0 auto 24px auto;
        }}

        .header-top {{
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin-bottom: 16px;
            flex-wrap: wrap;
            gap: 16px;
        }}

        h1 {{
            font-size: 1.75rem;
            font-weight: 700;
            color: var(--accent-color);
            display: flex;
            align-items: center;
            gap: 12px;
        }}

        .badge {{
            background: var(--accent-color);
            color: #000;
            font-size: 0.75rem;
            font-weight: 700;
            padding: 4px 8px;
            border-radius: 12px;
            text-transform: uppercase;
        }}

        .theme-toggle {{
            background: var(--card-bg);
            border: 1px solid var(--border-color);
            color: var(--text-color);
            padding: 8px 16px;
            border-radius: 8px;
            cursor: pointer;
            font-weight: 600;
            display: flex;
            align-items: center;
            gap: 8px;
        }}

        .theme-toggle:hover {{
            border-color: var(--accent-color);
        }}

        /* Remarks Note Box */
        .remarks-note {{
            background: var(--note-bg);
            border-left: 4px solid var(--note-border);
            padding: 20px;
            border-radius: 8px;
            margin-bottom: 24px;
            box-shadow: 0 4px 6px -1px rgba(0,0,0,0.1);
        }}

        .remarks-note h3 {{
            font-size: 1.1rem;
            color: var(--accent-color);
            margin-bottom: 10px;
            display: flex;
            align-items: center;
            gap: 8px;
        }}

        .remarks-note ul {{
            padding-left: 20px;
            color: var(--text-color);
        }}

        .remarks-note li {{
            margin-bottom: 8px;
            font-size: 0.92rem;
        }}

        .remarks-note code {{
            background: rgba(0,0,0,0.2);
            padding: 2px 6px;
            border-radius: 4px;
            font-family: monospace;
            font-size: 0.85rem;
            color: var(--warning-color);
        }}

        /* Controls / Search Bar */
        .controls-bar {{
            max-width: 1400px;
            margin: 0 auto 20px auto;
            display: flex;
            gap: 16px;
            flex-wrap: wrap;
            align-items: center;
            justify-content: space-between;
            background: var(--card-bg);
            padding: 16px;
            border-radius: 12px;
            border: 1px solid var(--border-color);
        }}

        .search-box {{
            flex: 1;
            min-width: 280px;
            position: relative;
        }}

        .search-box input {{
            width: 100%;
            padding: 10px 16px;
            border-radius: 8px;
            border: 1px solid var(--border-color);
            background: var(--input-bg);
            color: var(--text-color);
            font-size: 0.95rem;
            outline: none;
        }}

        .search-box input:focus {{
            border-color: var(--accent-color);
        }}

        .category-tabs {{
            display: flex;
            gap: 8px;
            flex-wrap: wrap;
        }}

        .tab-btn {{
            background: var(--input-bg);
            border: 1px solid var(--border-color);
            color: var(--text-muted);
            padding: 8px 12px;
            border-radius: 6px;
            cursor: pointer;
            font-size: 0.85rem;
            font-weight: 500;
        }}

        .tab-btn.active, .tab-btn:hover {{
            background: var(--accent-color);
            color: #000;
            border-color: var(--accent-color);
            font-weight: 600;
        }}

        .stats-counter {{
            font-size: 0.9rem;
            color: var(--text-muted);
            font-weight: 600;
        }}

        /* Main Table */
        .table-container {{
            max-width: 1400px;
            margin: 0 auto;
            background: var(--card-bg);
            border-radius: 12px;
            border: 1px solid var(--border-color);
            overflow: hidden;
            box-shadow: 0 10px 15px -3px rgba(0,0,0,0.1);
        }}

        table {{
            width: 100%;
            border-collapse: collapse;
            text-align: left;
        }}

        th {{
            background: var(--table-header-bg);
            padding: 14px 16px;
            font-size: 0.85rem;
            font-weight: 700;
            text-transform: uppercase;
            letter-spacing: 0.05em;
            color: var(--text-muted);
            border-bottom: 1px solid var(--border-color);
            position: sticky;
            top: 0;
            z-index: 10;
        }}

        td {{
            padding: 14px 16px;
            border-bottom: 1px solid var(--border-color);
            vertical-align: top;
            font-size: 0.9rem;
        }}

        tr:hover {{
            background: rgba(255,255,255,0.02);
        }}

        .icon-idx {{
            color: var(--text-muted);
            font-family: monospace;
            width: 40px;
        }}

        .icon-info {{
            width: 220px;
        }}

        .icon-name {{
            font-weight: 700;
            color: var(--accent-color);
            font-family: monospace;
            font-size: 0.95rem;
            display: block;
            margin-bottom: 4px;
        }}

        .icon-path {{
            font-size: 0.75rem;
            color: var(--text-muted);
            word-break: break-all;
            display: block;
        }}

        .icon-cat-tag {{
            display: inline-block;
            margin-top: 6px;
            font-size: 0.7rem;
            padding: 2px 6px;
            border-radius: 4px;
            background: rgba(255,255,255,0.06);
            border: 1px solid var(--border-color);
        }}

        /* Preview Containers */
        .preview-cell {{
            width: 140px;
            text-align: center;
        }}

        .preview-box {{
            width: 64px;
            height: 64px;
            margin: 0 auto;
            border-radius: 8px;
            border: 1px solid var(--border-color);
            background: #111827;
            display: flex;
            align-items: center;
            justify-content: center;
            padding: 4px;
            transition: transform 0.2s;
        }}

        [data-theme="light"] .preview-box {{
            background: #ffffff;
        }}

        .preview-box svg {{
            width: 100%;
            height: 100%;
            max-width: 56px;
            max-height: 56px;
        }}

        .new-icon-cell {{
            width: 320px;
        }}

        .drop-zone {{
            width: 100%;
            min-height: 80px;
            border: 2px dashed var(--border-color);
            border-radius: 8px;
            background: var(--input-bg);
            padding: 8px;
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            gap: 8px;
            position: relative;
            transition: border-color 0.2s, background-color 0.2s;
        }}

        .drop-zone:hover, .drop-zone.dragover {{
            border-color: var(--accent-color);
            background: rgba(56, 189, 248, 0.05);
        }}

        .drop-zone textarea {{
            width: 100%;
            height: 60px;
            background: transparent;
            border: none;
            color: var(--text-color);
            font-family: monospace;
            font-size: 0.75rem;
            resize: vertical;
            outline: none;
        }}

        .drop-zone-placeholder {{
            font-size: 0.75rem;
            color: var(--text-muted);
            text-align: center;
            pointer-events: none;
        }}

        .new-preview-box {{
            width: 48px;
            height: 48px;
            border-radius: 6px;
            border: 1px solid var(--border-color);
            display: none;
            align-items: center;
            justify-content: center;
            padding: 2px;
            background: #111827;
        }}

        [data-theme="light"] .new-preview-box {{
            background: #ffffff;
        }}

        .new-preview-box.has-svg {{
            display: flex;
        }}

        .remarks-cell {{
            font-size: 0.85rem;
            color: var(--text-muted);
            line-height: 1.4;
        }}

        .remarks-cell ul {{
            padding-left: 16px;
        }}

        .btn-copy {{
            background: var(--input-bg);
            border: 1px solid var(--border-color);
            color: var(--text-color);
            padding: 4px 8px;
            border-radius: 4px;
            cursor: pointer;
            font-size: 0.75rem;
            margin-top: 6px;
        }}

        .btn-copy:hover {{
            border-color: var(--accent-color);
            color: var(--accent-color);
        }}
    </style>
</head>
<body>

    <header>
        <div class="header-top">
            <h1>
                TANIT Icon Pack Migration & Replacement Guide
                <span class="badge">100% Coverage (602 Icons)</span>
            </h1>
            <button class="theme-toggle" onclick="toggleTheme()">
                <span id="theme-icon">🌙</span> Toggle Light/Dark Mode
            </button>
        </div>

        <!-- Technical Remarks Note -->
        <div class="remarks-note">
            <h3>📌 Developer Notes & Technical Requirements for Icon Replacement</h3>
            <ul>
                <li><strong>Canvas & ViewBox Specification:</strong> All SVG icons must use <code>viewBox="0 0 64 64"</code> with no fixed width/height attributes on the outer <code>&lt;svg&gt;</code> element. Artwork should be optically centered at <code>(32,32)</code> inside a maximum extent of 58x58.</li>
                <li><strong>Semantic Palette & Theme Roles:</strong> Avoid hardcoded hex colors or non-standard color strings. Use exact TANIT semantic source roles for automatic Light/Dark theme rendering:
                    <ul>
                        <li><code>INK</code> (<code>#34465b</code>): Object contours & primary linework</li>
                        <li><code>P1</code> (<code>#e2e8ef</code>), <code>P2</code> (<code>#b8c3cf</code>), <code>P3</code> (<code>#8e9faf</code>): Passive reference faces (Top, Left, Right)</li>
                        <li><code>A1</code> (<code>#b9ddf8</code>), <code>A2</code> (<code>#328bd3</code>), <code>A3</code> (<code>#236ead</code>): Active result faces & primary action strokes</li>
                        <li><code>GUIDE</code> (<code>#6f879c</code>): Sparse construction geometry</li>
                        <li><code>currentColor</code>: Flat UI & toolbar icons</li>
                    </ul>
                </li>
                <li><strong>Stroke Weights & Shapes:</strong> Geometry contour: <code>2.55</code>, Action/Sketch stroke: <code>4.25</code>, Navigation: <code>5.6</code>. Stroke linecaps and linejoins must be <code>round</code>.</li>
                <li><strong>Clean-Room & Originality Rules:</strong> Never copy or derive icons from commercial CAD software (SolidWorks, Inventor, Fusion360, Creo, CATIA). All assets must be original or under open/permissive licenses with an entry added to <code>ATTRIBUTION.md</code>.</li>
                <li><strong>Verification Workflow:</strong> After placing new SVG files into <code>crates/look/icons/design/svg/</code> or <code>assets/icons/</code>, run <code>cargo xtask icons</code> and <code>cargo xtask assets</code> to compile assets and verify compliance.</li>
            </ul>
        </div>
    </header>

    <div class="controls-bar">
        <div class="search-box">
            <input type="text" id="searchInput" placeholder="Search icon ID or path (e.g. extrude, box, save, weld)..." oninput="filterIcons()">
        </div>
        <div class="category-tabs">
            <button class="tab-btn active" onclick="setCategory('all', this)">All (602)</button>

            <button class="tab-btn" onclick="setCategory('flat', this)">Flat Controls (119)</button>

            <button class="tab-btn" onclick="setCategory('model', this)">3D Model & Features (453)</button>

            <button class="tab-btn" onclick="setCategory('small', this)">Small Variants (10)</button>

            <button class="tab-btn" onclick="setCategory('workspace', this)">Workspace (4)</button>

            <button class="tab-btn" onclick="setCategory('assets', this)">App & Docs (16)</button>

        </div>
        <div class="stats-counter" id="statsCounter">Showing 602 of 602 icons</div>
    </div>

    <div class="table-container">
        <table>
            <thead>
                <tr>
                    <th class="icon-idx">#</th>
                    <th class="icon-info">Icon ID & Path</th>
                    <th class="preview-cell">Old Icon</th>
                    <th class="new-icon-cell">New Icon Slot (Paste SVG / File)</th>
                    <th class="remarks-cell">Category Remarks & Guidelines</th>
                </tr>
            </thead>
            <tbody id="iconTableBody">
"""

# Category specific remarks helper
def get_remarks(cat_key, icon_id):
    if cat_key == "model":
        return "3D Modelling Feature: Requires 2.55 contour stroke, 4.25 action stroke. Uses canonical isometric cube projection."
    elif cat_key == "flat":
        return "Flat App/Navigation Control: Single monochrome <code>currentColor</code> stroke (5.6 weight). No filled 3D faces."
    elif cat_key == "small":
        return "Small Optical Variant (16px): Simplified geometry optimized for low-resolution timeline/browser display."
    elif cat_key == "workspace":
        return "Workspace Mode Mark: Recognizable branding mark representing a major TANIT environment."
    elif cat_key == "documents":
        return "Document Type Asset: File type identifier used in document browser and OS file association."
    elif cat_key == "app":
        return "App Branding Icon: Platform logo mark for window chrome, menu bar, and dock."
    elif cat_key == "help":
        return "Help Illustration: Visual overlay diagram used in interactive command guidance."
    return "Standard SVG Asset."

for item in icons:
    idx = item["index"]
    icon_id = html.escape(item["id"])
    path = html.escape(item["path"])
    cat = html.escape(item["category"])
    cat_key = item["cat_key"]
    svg_raw = item["svg"]
    remarks = get_remarks(cat_key, icon_id)

    html_content += f"""
                <tr class="icon-row" data-cat="{cat_key}" data-id="{icon_id.lower()}" data-path="{path.lower()}">
                    <td class="icon-idx">{idx}</td>
                    <td class="icon-info">
                        <span class="icon-name">{icon_id}</span>
                        <span class="icon-path">{path}</span>
                        <span class="icon-cat-tag">{cat}</span>
                    </td>
                    <td class="preview-cell">
                        <div class="preview-box">
                            {svg_raw}
                        </div>
                        <button class="btn-copy" onclick="copySvg(this)">Copy Old SVG</button>
                        <div style="display:none;" class="raw-svg-data">{html.escape(svg_raw)}</div>
                    </td>
                    <td class="new-icon-cell">
                        <div class="drop-zone">
                            <div class="new-preview-box" id="prev-{idx}"></div>
                            <textarea placeholder="Paste new &lt;svg&gt; code here..." oninput="updateNewPreview({idx}, this.value)"></textarea>
                            <span class="drop-zone-placeholder">Slot Empty (Ready for New Pack)</span>
                        </div>
                    </td>
                    <td class="remarks-cell">
                        <ul>
                            <li>{remarks}</li>
                            <li>Path: <code>{path}</code></li>
                        </ul>
                    </td>
                </tr>
"""

html_content += """
            </tbody>
        </table>
    </div>

    <script>
        let currentCat = 'all';

        function toggleTheme() {
            const body = document.body;
            const current = body.getAttribute('data-theme');
            const newTheme = current === 'light' ? 'dark' : 'light';
            body.setAttribute('data-theme', newTheme);
            document.getElementById('theme-icon').textContent = newTheme === 'light' ? '☀️' : '🌙';
        }

        function setCategory(cat, btn) {
            currentCat = cat;
            document.querySelectorAll('.tab-btn').forEach(b => b.classList.remove('active'));
            btn.classList.add('active');
            filterIcons();
        }

        function filterIcons() {
            const query = document.getElementById('searchInput').value.toLowerCase().trim();
            const rows = document.querySelectorAll('.icon-row');
            let visibleCount = 0;

            rows.forEach(row => {
                const cat = row.getAttribute('data-cat');
                const id = row.getAttribute('data-id');
                const path = row.getAttribute('data-path');

                const matchesCat = (currentCat === 'all') || 
                                   (currentCat === 'assets' && (cat === 'app' || cat === 'documents' || cat === 'help')) ||
                                   (cat === currentCat);
                const matchesQuery = !query || id.includes(query) || path.includes(query);

                if (matchesCat && matchesQuery) {
                    row.style.display = '';
                    visibleCount++;
                } else {
                    row.style.display = 'none';
                }
            });

            document.getElementById('statsCounter').textContent = `Showing ${visibleCount} of 602 icons`;
        }

        function copySvg(btn) {
            const rawSvg = btn.parentNode.querySelector('.raw-svg-data').textContent;
            navigator.clipboard.writeText(rawSvg).then(() => {
                const oldText = btn.textContent;
                btn.textContent = 'Copied!';
                btn.style.color = '#4ade80';
                setTimeout(() => {
                    btn.textContent = oldText;
                    btn.style.color = '';
                }, 1500);
            });
        }

        function updateNewPreview(idx, value) {
            const prevBox = document.getElementById(`prev-${idx}`);
            if (value.trim().startsWith('<svg')) {
                prevBox.innerHTML = value;
                prevBox.classList.add('has-svg');
            } else {
                prevBox.innerHTML = '';
                prevBox.classList.remove('has-svg');
            }
        }
    </script>
</body>
</html>
"""

with open("docs/design/icon_pack_migration_guide.html", "w", encoding="utf-8") as f:
    f.write(html_content)

print("HTML Migration Guide generated successfully at docs/design/icon_pack_migration_guide.html!")
