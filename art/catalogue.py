import hashlib
import json
import os
import sys
import zipfile

from PIL import Image

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
with open(os.path.join(root, "art", "certified.txt")) as f:
    prints = dict(line.split() for line in f)
offers = []
for name in sorted(os.listdir(os.path.join(root, "extensions"))):
    folder, archive = os.path.join(root, "extensions", name), os.path.join(out, name + ".zip")
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_STORED) as z:
        for file in sorted(os.listdir(folder)):
            with open(os.path.join(folder, file), "rb") as f:
                z.writestr(zipfile.ZipInfo(file, (2026, 1, 1, 0, 0, 0)), f.read())
    with open(archive, "rb") as f:
        data = f.read()
    with open(os.path.join(folder, "extension.json"), encoding="utf-8") as f:
        about = json.load(f)
    if about["type"] == "decor":
        picture = Image.open(os.path.join(folder, "decor.png")).convert("RGBA").resize((240, 240), Image.LANCZOS)
    else:
        picture = Image.open(os.path.join(folder, "wave.png")).convert("RGBA").crop((6 * 240, 0, 7 * 240, 240))
    picture.save(os.path.join(out, name + ".png"), optimize=True)
    offers.append({"id": name, "name": about["name"], "author": about.get("author", ""), "type": about["type"], "version": about.get("version", "0"), "weight": len(data), "sha256": hashlib.sha256(data).hexdigest(), "print": prints.get(name, "")})
    print(name, len(data) >> 20, "Mo")
with open(os.path.join(out, "catalogue.json"), "w", encoding="utf-8", newline="\n") as f:
    json.dump({"extensions": offers}, f, ensure_ascii=False, indent=1)
