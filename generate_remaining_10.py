import tomllib
import json
import csv
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_dir = root / "crates/look/icons/tanit"
mapping_path = tanit_dir / "mapping.toml"
index_csv = tanit_dir / "index.csv"

with open(mapping_path, "rb") as f:
    mapping_doc = tomllib.load(f)

preserved = mapping_doc.get("preserve", {})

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
    "description": "TANIT Remaining 10 Missing Icons Template",
    "total_remaining_icons": len(missing_items),
    "missing_icons": missing_items
}

out_downloads = Path("/home/m/Downloads/tanit_remaining_10_icons.json")
out_root = root / "tanit_remaining_10_icons.json"

json_str = json.dumps(payload, indent=2, ensure_ascii=False)
out_downloads.write_text(json_str, encoding="utf-8")
out_root.write_text(json_str, encoding="utf-8")

print(f"Generated tanit_remaining_10_icons.json with {len(missing_items)} items.")
