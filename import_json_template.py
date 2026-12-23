#!/usr/bin/env python3
"""
Imports replacement SVGs from a populated JSON payload (such as tanit_icon_replacement_template.json
or tanit_migration_export.json) directly into crates/look/icons/tanit/.
"""
import sys
import json
import csv
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_dir = root / "crates/look/icons/tanit"
index_csv = tanit_dir / "index.csv"

# Load current index.csv mapping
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

# Candidate JSON files
candidates = [
    Path("/home/m/Downloads/tanit_icon_replacement_template.json"),
    root / "tanit_icon_replacement_template.json",
    Path("/home/m/Downloads/tanit_migration_export.json"),
    Path("/home/m/Downloads/tanit_migration_export (1).json"),
]

target_json = None
for c in candidates:
    if c.is_file():
        target_json = c
        break

if not target_json:
    print("Error: No replacement JSON file found.")
    sys.exit(1)

print(f"Reading icon replacements from: {target_json}")
data = json.loads(target_json.read_text(encoding="utf-8"))

replacements = data.get("icon_replacements", [])
updated_count = 0

for item in replacements:
    icon_id = item.get("id", "").strip()
    icon_path = item.get("path", "").strip()
    svg = item.get("replacement_svg", "").strip() or item.get("svg", "").strip()

    if not svg or not svg.startswith("<svg"):
        continue

    target_rel = None
    if icon_path and (tanit_dir / icon_path).is_file():
        target_rel = icon_path
    elif icon_id in csv_mapping:
        target_rel = csv_mapping[icon_id]
    elif icon_id.lower() in csv_mapping:
        target_rel = csv_mapping[icon_id.lower()]
    else:
        candidates = list(tanit_dir.rglob(f"{icon_id}.svg"))
        if candidates:
            target_rel = candidates[0].relative_to(tanit_dir).as_posix()
        elif icon_path:
            target_rel = icon_path

    if target_rel:
        dest = tanit_dir / target_rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(svg, encoding="utf-8")
        updated_count += 1
        print(f"  Applied [{icon_id}]: {target_rel}")

print(f"\nImport finished: Applied {updated_count} replacement SVGs into crates/look/icons/tanit/")
