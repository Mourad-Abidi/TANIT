#!/usr/bin/env python3
import json
import csv
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_dir = root / "crates/look/icons/tanit"
index_csv = tanit_dir / "index.csv"

# Load current TANIT index.csv mapping
csv_mapping = {}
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

p = Path("/home/m/Downloads/tanit_new_icons.json")
data = json.loads(p.read_text(encoding="utf-8"))

updated_count = 0

for cat in data.get("categories", []):
    for item in cat.get("icons", []):
        name = item.get("name", "").strip()
        path = item.get("path", "").strip()
        svg = item.get("svg", "").strip()
        stem = Path(path).stem if path else ""

        target_rel = None
        if path and (tanit_dir / path).is_file():
            target_rel = path
        elif stem and (tanit_dir / f"{stem}.svg").is_file():
            target_rel = f"{stem}.svg"
        elif name in csv_mapping:
            target_rel = csv_mapping[name]
        elif stem in csv_mapping:
            target_rel = csv_mapping[stem]
        elif name.lower() in csv_mapping:
            target_rel = csv_mapping[name.lower()]
        else:
            candidates = list(tanit_dir.rglob(f"{name}.svg")) or list(tanit_dir.rglob(f"{stem}.svg"))
            if candidates:
                target_rel = candidates[0].relative_to(tanit_dir).as_posix()
            elif path:
                target_rel = path

        if target_rel and svg:
            dest = tanit_dir / target_rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_text(svg, encoding="utf-8")
            updated_count += 1

print(f"Successfully applied {updated_count} default SVG icons from tanit_new_icons.json to crates/look/icons/tanit/")
