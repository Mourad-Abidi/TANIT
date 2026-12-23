import tomllib
import json
import csv
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_dir = root / "crates/look/icons/tanit"
mapping_path = tanit_dir / "mapping.toml"
index_csv = tanit_dir / "index.csv"

with open(mapping_path, "rb") as f:
    doc = tomllib.load(f)

preserved = doc.get("preserve", {})

# Map index.csv entries
csv_info = {}
with open(index_csv, encoding="utf-8") as f:
    reader = csv.reader(f)
    next(reader, None)
    for row in reader:
        if not row: continue
        rpath = row[0].strip()
        rname = row[1].strip()
        rkey = row[2].strip() if len(row) > 2 else ""
        if rkey and rkey != "-":
            csv_info[rkey] = (rname, rpath)

missing_items = []
for icon_id, reason in preserved.items():
    name, rpath = csv_info.get(icon_id, (icon_id.replace("_", " ").title(), f"cad/design/icons/{icon_id}.svg"))
    missing_items.append({
        "id": icon_id,
        "name": name,
        "path": rpath,
        "preservation_reason": reason,
        "replacement_svg": ""
    })

payload = {
    "version": "1.0",
    "description": "TANIT Missing & Fallback Icons Template — Fill in replacement_svg string with your <svg>...</svg> markup for any missing icon ID.",
    "total_missing_icons": len(missing_items),
    "missing_icons": missing_items
}

out_root = root / "tanit_missing_icons_template.json"
out_downloads = Path("/home/m/Downloads/tanit_missing_icons_template.json")

json_str = json.dumps(payload, indent=2, ensure_ascii=False)
out_root.write_text(json_str, encoding="utf-8")
out_downloads.write_text(json_str, encoding="utf-8")

print(f"Generated missing icons template with {len(missing_items)} items at:")
print(f"  1. {out_root}")
print(f"  2. {out_downloads}")
