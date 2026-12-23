import csv
import json
from pathlib import Path

root = Path("/home/m/Downloads/TANIT")
tanit_dir = root / "crates/look/icons/tanit"
index_csv = tanit_dir / "index.csv"

icons = []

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

        icons.append({
            "id": icon_id,
            "name": name,
            "path": rel_path,
            "replacement_svg": ""
        })

palette_tokens = [
    { "token_name": "ink", "purpose": "Outlines and details drawn over a face", "current_light_hex": "#34465b", "current_dark_hex": "#1f2021", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "line", "purpose": "Line art sitting directly on UI background", "current_light_hex": "#34465b", "current_dark_hex": "#dbe4ee", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "passive-1", "purpose": "Passive geometry, lightest face", "current_light_hex": "#e2e8ef", "current_dark_hex": "#8da3c3", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "passive-2", "purpose": "Passive geometry, middle face", "current_light_hex": "#b8c3cf", "current_dark_hex": "#6d81a2", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "passive-3", "purpose": "Darkest passive face", "current_light_hex": "#8e9faf", "current_dark_hex": "#546782", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "gap", "purpose": "Erases earlier artwork to transparency", "current_light_hex": "#ffffff", "current_dark_hex": "#1e2530", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "guide", "purpose": "Construction and guide dots", "current_light_hex": "#6f879c", "current_dark_hex": "#8093a4", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "active-1", "purpose": "Changed/result geometry, palest face", "current_light_hex": "#b9ddf8", "current_dark_hex": "#4ea1dc", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "active-2", "purpose": "Changed/result geometry, middle face", "current_light_hex": "#328bd3", "current_dark_hex": "#3287d1", "new_light_hex": "", "new_dark_hex": "" },
    { "token_name": "active-3", "purpose": "Strongest blue: strokes and accents", "current_light_hex": "#236ead", "current_dark_hex": "#2976b8", "new_light_hex": "", "new_dark_hex": "" }
]

template = {
    "version": "1.0",
    "description": "TANIT Icon & Palette Replacement Template — Fill in replacement_svg for icons, or new_light_hex/new_dark_hex for palette tokens.",
    "total_icons": len(icons),
    "icon_replacements": icons,
    "palette_modifications": palette_tokens
}

# Output to project root and Downloads
out_root = root / "tanit_icon_replacement_template.json"
out_downloads = Path("/home/m/Downloads/tanit_icon_replacement_template.json")

json_str = json.dumps(template, indent=2, ensure_ascii=False)
out_root.write_text(json_str, encoding="utf-8")
out_downloads.write_text(json_str, encoding="utf-8")

print(f"Generated template with {len(icons)} icon slots at:")
print(f"  1. {out_root}")
print(f"  2. {out_downloads}")
