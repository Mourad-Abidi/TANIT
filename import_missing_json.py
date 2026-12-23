#!/usr/bin/env python3
import sys
import json
import tomllib
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_dir = root / "crates/look/icons/tanit"
mapping_path = tanit_dir / "mapping.toml"

# Candidate JSON files for missing icons
candidates = [
    Path("/home/m/Downloads/tanit_missing_icons_template (1).json"),
    Path("/home/m/Downloads/tanit_missing_icons_filled.json"),
    Path("/home/m/Downloads/tanit_missing_icons_template.json"),
    root / "tanit_missing_icons_template.json",
]

target_json = None
for c in candidates:
    if c.is_file():
        # Check if it has filled replacement SVGs
        try:
            data = json.loads(c.read_text(encoding="utf-8"))
            items = data.get("missing_icons", [])
            if any((x.get("replacement_svg") or x.get("svg") or "").strip().startswith("<svg") for x in items):
                target_json = c
                break
        except Exception:
            pass

if not target_json:
    print("Error: No non-empty missing icons JSON file found.")
    sys.exit(1)

print(f"Reading missing icon replacements from: {target_json.name}")
data = json.loads(target_json.read_text(encoding="utf-8"))

missing_icons = data.get("missing_icons", [])

with open(mapping_path, "rb") as f:
    mapping_doc = tomllib.load(f)

mappings = mapping_doc.get("map", {})
preserved = mapping_doc.get("preserve", {})

applied_count = 0
mapping_modified = False

for item in missing_icons:
    icon_id = item.get("id", "").strip()
    icon_path = item.get("path", "").strip()
    svg = (item.get("replacement_svg") or item.get("svg") or "").strip()

    if not svg or not svg.startswith("<svg"):
        continue

    if not icon_path:
        icon_path = f"cad/design/icons/{icon_id}.svg"

    dest = tanit_dir / icon_path
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(svg, encoding="utf-8")

    # Move from preserve to map in mapping.toml
    if icon_id in preserved:
        del preserved[icon_id]
        mappings[icon_id] = icon_path
        mapping_modified = True

    applied_count += 1
    print(f"  Applied [{icon_id}]: {icon_path}")

if mapping_modified:
    lines = ["# TANIT Icon Pack Mapping Configuration\n\n[map]\n"]
    for k in sorted(mappings.keys()):
        lines.append(f'{k} = "{mappings[k]}"\n')
    lines.append("\n[preserve]\n")
    for k in sorted(preserved.keys()):
        lines.append(f'{k} = "{preserved[k]}"\n')
    mapping_path.write_text("".join(lines), encoding="utf-8")
    print("Updated mapping.toml cleanly.")

print(f"\nImport finished: Applied {applied_count} missing icon SVGs!")
print(f"Remaining preserved/missing icons: {len(preserved)}")
