#!/usr/bin/env python3
"""
Imports ONLY user-pasted new SVG icons from column 4 ("NEW ICON SLOT")
of icon_pack_migration_guide__2_.html or TANIT_ICON_PALETTE_WORKBENCH.html into crates/look/icons/tanit/.
NEVER extracts or overwrites using old icons from column 3.
"""
import sys
import csv
from pathlib import Path
from bs4 import BeautifulSoup

root = Path("/home/m/Downloads/TANIT")
tanit_icons_dir = root / "crates/look/icons/tanit"
index_csv = tanit_icons_dir / "index.csv"

# Load TANIT index.csv mapping
csv_mapping = {}
if index_csv.is_file():
    with open(index_csv, encoding="utf-8") as f:
        reader = csv.reader(f)
        next(reader, None)
        for row in reader:
            if not row: continue
            rpath = row[0].strip()
            rname = row[1].strip()
            rkey = row[2].strip() if len(row) > 2 else ""
            stem = Path(rpath).stem
            if rkey and rkey != "-":
                csv_mapping[rkey] = rpath
            csv_mapping[stem] = rpath
            csv_mapping[rname.lower()] = rpath

# Candidate HTML files to search for user replacements
candidates = [
    Path("/home/m/Downloads/icon_pack_migration_guide__2_.html"),
    Path("/home/m/Downloads/icon_pack_migration_guide (2).html"),
    Path("/home/m/Downloads/icon_pack_migration_guide (1).html"),
    Path("/home/m/Downloads/icon_pack_migration_guide.html"),
    Path("/home/m/Downloads/new_icon_pack_.html"),
    root / "TANIT_ICON_PALETTE_WORKBENCH.html",
]

target_html = None
for c in candidates:
    if c.is_file():
        target_html = c
        break

if not target_html:
    print("Error: No migration guide HTML file found in /home/m/Downloads/")
    sys.exit(1)

print(f"Scanning for NEW SVG replacements in column 4 of: {target_html.name}")
soup = BeautifulSoup(target_html.read_text(encoding="utf-8"), "html.parser")

table = soup.find("table")
rows = table.find_all("tr") if table else []

updated_count = 0
for i, row in enumerate(rows[1:], 1):
    tds = row.find_all("td")
    if len(tds) < 4:
        continue

    # Column 1/2: Icon ID & Path
    col_info = tds[1]
    name_el = col_info.find(class_="icon-name") or col_info.find(class_="icon-meta")
    path_el = col_info.find(class_="icon-path") or col_info.find(class_="icon-subpath")

    icon_name = name_el.text.strip() if name_el else ""
    icon_path_str = path_el.text.strip() if path_el else ""

    # Column 4 (index 3) is strictly "NEW ICON SLOT (PASTE SVG / FILE)"
    col_new = tds[3]
    ta = col_new.find("textarea")
    ta_val = ""
    if ta:
        ta_val = ta.contents[0].strip() if ta.contents else ta.text.strip()

    # Check for inline SVG inside col_new (NOT column 3)
    new_svg_el = col_new.find("svg")

    svg_content = ""
    if ta_val and ta_val.startswith("<svg"):
        svg_content = ta_val
    elif new_svg_el:
        svg_content = str(new_svg_el)

    # STRICT CHECK: Only process if a NEW SVG was explicitly pasted/added in column 4
    if not svg_content or not svg_content.startswith("<svg"):
        continue

    # Determine target destination file in crates/look/icons/tanit/
    target_rel = None
    if icon_path_str and (tanit_icons_dir / icon_path_str).is_file():
        target_rel = icon_path_str
    elif icon_name in csv_mapping:
        target_rel = csv_mapping[icon_name]
    elif icon_name.lower() in csv_mapping:
        target_rel = csv_mapping[icon_name.lower()]
    else:
        candidates_matching = list(tanit_icons_dir.rglob(f"{icon_name}.svg"))
        if candidates_matching:
            target_rel = candidates_matching[0].relative_to(tanit_icons_dir).as_posix()

    if target_rel:
        dest_file = tanit_icons_dir / target_rel
        dest_file.parent.mkdir(parents=True, exist_ok=True)
        dest_file.write_text(svg_content, encoding="utf-8")
        updated_count += 1
        print(f"Updated: {target_rel}")

print(f"\nImport finished: {updated_count} NEW SVG icon replacements applied from Column 4.")
