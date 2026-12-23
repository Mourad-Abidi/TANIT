#!/usr/bin/env python3
import sys
import json
import csv
import tomllib
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_dir = root / "crates/look/icons/tanit"
mapping_path = tanit_dir / "mapping.toml"
index_csv = tanit_dir / "index.csv"

json_file = Path("/home/m/Downloads/missing_icons.json")
if not json_file.is_file():
    json_file = Path("/home/m/Downloads/tanit_missing_icons_template.json")

if not json_file.is_file():
    print("Error: No missing icons JSON payload found.")
    sys.exit(1)

print(f"Reading missing icon payload from: {json_file.name}")
data = json.loads(json_file.read_text(encoding="utf-8"))

missing_icons = data.get("missing_icons", [])

with open(mapping_path, "rb") as f:
    mapping_doc = tomllib.load(f)

mappings = mapping_doc.get("map", {})
preserved = mapping_doc.get("preserve", {})

# Load current index.csv rows
csv_rows = []
known_csv_paths = set()
with open(index_csv, "r", encoding="utf-8") as f:
    reader = csv.reader(f)
    header = next(reader, None)
    for row in reader:
        if row:
            csv_rows.append(row)
            known_csv_paths.add(row[0].strip())

applied = 0
still_missing = []
csv_updated = False

for item in missing_icons:
    icon_id = item.get("id", "").strip()
    icon_name = item.get("name", "").strip() or icon_id.replace("_", " ").title()
    icon_path = item.get("path", "").strip()
    svg = (item.get("replacement_svg") or item.get("svg") or "").strip()

    if svg and svg.startswith("<svg"):
        if not icon_path:
            icon_path = f"cad/design/icons/{icon_id}.svg"

        dest = tanit_dir / icon_path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(svg, encoding="utf-8")

        # Update index.csv if path not present
        if icon_path not in known_csv_paths:
            csv_rows.append([icon_path, icon_name, icon_id])
            known_csv_paths.add(icon_path)
            csv_updated = True

        if icon_id in preserved:
            del preserved[icon_id]
        mappings[icon_id] = icon_path
        applied += 1
        print(f"  Applied [{icon_id}]: {icon_path}")
    else:
        still_missing.append((icon_id, icon_name, icon_path))

# Rewrite index.csv if new paths added
if csv_updated:
    with open(index_csv, "w", encoding="utf-8", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["path", "name", "old_key"])
        writer.writerows(csv_rows)
    print("Updated index.csv with new icon asset paths.")

# Rewrite mapping.toml cleanly
lines = ["# TANIT Icon Pack Mapping Configuration\n\n[map]\n"]
for k in sorted(mappings.keys()):
    lines.append(f'{k} = "{mappings[k]}"\n')
lines.append("\n[preserve]\n")
for k in sorted(preserved.keys()):
    lines.append(f'{k} = "{preserved[k]}"\n')

mapping_path.write_text("".join(lines), encoding="utf-8")

print(f"\nApplied {applied} missing icon SVGs!")
print(f"Remaining preserved/missing icons: {len(still_missing)}")
for item in still_missing:
    print(f"   Missing ID: {item[0]:<25} | Name: {item[1]} | Path: {item[2]}")
