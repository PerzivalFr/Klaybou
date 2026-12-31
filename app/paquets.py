import argparse
import io
import json
import os
import plistlib
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
TRIPLES = {"linux-x64": "x86_64-unknown-linux-musl", "linux-arm64": "aarch64-unknown-linux-musl", "macos-arm64": "aarch64-apple-darwin", "macos-x64": "x86_64-apple-darwin"}
CHIPS = {"linux-x64": (18, b"\x3e\x00"), "linux-arm64": (18, b"\xb7\x00"), "macos-arm64": (4, b"\x0c\x00\x00\x01"), "macos-x64": (4, b"\x07\x00\x00\x01")}
MAGIC = {"linux": b"\x7fELF", "macos": b"\xcf\xfa\xed\xfe"}
RULE = "=" * 78

INSTALL = """#!/bin/sh
set -e
cd "$(dirname "$0")"
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/256x256/apps"
mkdir -p "$bin" "$apps" "$icons"
pkill -u "$(id -u)" -x klaybou 2>/dev/null && sleep 1 || true
install -m 755 Klaybou "$bin/klaybou"
install -m 644 klaybou.png "$icons/klaybou.png"
printf '[Desktop Entry]\\nType=Application\\nName=Klaybou\\nComment=See what your Claude Code sessions are doing\\nExec="%s/klaybou"\\nIcon=klaybou\\nTerminal=false\\nCategories=Utility;\\n' "$bin" > "$apps/klaybou.desktop"
echo "Klaybou is installed. Start it from your applications menu, or run: $bin/klaybou"
"""

MIT = """MIT License

Copyright (c) {owner}

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""


def read(*path):
    with open(os.path.join(*path), "rb") as file:
        return file.read()


def version():
    return re.search(r'^version = "(\d+\.\d+\.\d+)"', read(HERE, "Cargo.toml").decode(), re.M).group(1)


def program(folder, target, profile):
    data = read(folder, TRIPLES[target], profile, "Klaybou")
    at, chip = CHIPS[target]
    if not data.startswith(MAGIC[target.split("-")[0]]) or data[at:at + len(chip)] != chip:
        sys.exit(f"{target} : ce programme est fait pour un autre ordinateur")
    return data


def used(target):
    order = [os.environ.get("CARGO", "cargo"), "metadata", "--format-version", "1", "--locked", "--filter-platform", TRIPLES[target]]
    about = json.loads(subprocess.run(order, cwd=HERE, check=True, stdout=subprocess.PIPE).stdout)
    nodes = {node["id"]: node for node in about["resolve"]["nodes"]}
    root = about["resolve"]["root"]
    seen, left = {root}, [root]
    while left:
        for link in nodes[left.pop()]["deps"]:
            if link["pkg"] not in seen and any(kind["kind"] is None for kind in link["dep_kinds"]):
                seen.add(link["pkg"])
                left.append(link["pkg"])
    return sorted((p for p in about["packages"] if p["id"] in seen - {root}), key=lambda p: (p["name"], p["version"]))


def terms(package):
    folder = os.path.dirname(package["manifest_path"])
    files = sorted(f for f in os.listdir(folder) if re.match(r"(?i)(licen[sc]e|copying|unlicense)", f) and os.path.isfile(os.path.join(folder, f)))
    chosen = [f for f in files if re.search(r"(?i)mit", f)][:1] or [f for f in files if not re.search(r"(?i)apache|unicode|gpl", f)][:1] or files[:1]
    chosen += [f for f in files if re.search(r"(?i)unicode", f) and f not in chosen]
    if chosen:
        return "\n\n".join(read(folder, f).decode("utf-8", "replace").replace("\r\n", "\n").strip("\n") for f in chosen)
    if "MIT" not in (package["license"] or ""):
        sys.exit(f"{package['name']} : licence introuvable")
    return MIT.format(owner=", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"]) or f"the {package['name']} contributors")


def notices(target):
    groups = {}
    for package in used(target):
        groups.setdefault(terms(package), []).append(f"{package['name']} {package['version']}")
    groups.setdefault(MIT.format(owner="The Rust Project Contributors"), []).append("Rust standard library")
    if target.startswith("linux"):
        groups.setdefault(MIT.format(owner="2005-2020 Rich Felker, et al."), []).append("musl libc")
    text = f"Klaybou for {'Linux' if target.startswith('linux') else 'macOS'} includes these libraries, under the MIT license or a license as permissive.\n"
    for words, names in sorted(groups.items(), key=lambda g: g[1][0].lower()):
        text += f"\n{RULE}\n{', '.join(names)}\n{RULE}\n\n{words}\n"
    return text.encode()


# Sans signature de toute l'app, macOS la dit endommagée et refuse de l'ouvrir.
def sign(parts, app, archive):
    shutil.rmtree(app, ignore_errors=True)
    for part, data, mode in parts:
        path = os.path.join(app, "Contents", part)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as file:
            file.write(data)
        os.chmod(path, mode)
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", app], check=True)
    subprocess.run(["/usr/bin/ditto", "-c", "-k", "--keepParent", app, archive], check=True)


def linux(path, parts):
    with tarfile.open(path, "w:gz") as archive:
        for part, data, mode in parts:
            entry = tarfile.TarInfo(f"klaybou/{part}")
            entry.size, entry.mode = len(data), mode
            archive.addfile(entry, io.BytesIO(data))


def macos(path, parts, folder):
    if sys.platform == "darwin":
        return sign(parts, os.path.join(folder, "Klaybou.app"), path)
    print("Pas de Mac ici : l'app n'est pas signée, elle ne s'ouvrira pas.")
    with zipfile.ZipFile(path, "w") as archive:
        for part, data, mode in parts:
            entry = zipfile.ZipInfo(f"Klaybou.app/Contents/{part}")
            entry.create_system, entry.external_attr, entry.compress_type = 3, (0o100000 | mode) << 16, zipfile.ZIP_DEFLATED
            archive.writestr(entry, data)


def about():
    major, minor, patch = map(int, version().split("."))
    return {
        "CFBundleName": "Klaybou", "CFBundleDisplayName": "Klaybou", "CFBundleIdentifier": "io.github.klaybou", "CFBundleExecutable": "Klaybou",
        "CFBundlePackageType": "APPL", "CFBundleIconFile": "klaybou", "CFBundleShortVersionString": version(), "CFBundleVersion": str(major * 10000 + minor * 100 + patch), "LSMinimumSystemVersion": "14.0",
        "LSUIElement": True, "NSHighResolutionCapable": True, "NSAppleEventsUsageDescription": "Klaybou checks whether music is playing so it can dance.",
    }


def main():
    asked = argparse.ArgumentParser()
    asked.add_argument("sortie")
    asked.add_argument("cibles", nargs="*", metavar="cible", help=", ".join(TRIPLES))
    asked.add_argument("--programmes", default=os.path.join(HERE, "target"))
    asked.add_argument("--profil", default="release")
    asked.add_argument("--racine", default=os.path.dirname(HERE))
    given = asked.parse_args()
    if set(given.cibles) - set(TRIPLES):
        asked.error("cibles possibles : " + ", ".join(TRIPLES))
    os.makedirs(given.sortie, exist_ok=True)
    icon = lambda kind: read(given.racine, "art", "icon", "klaybou." + kind)
    for target in given.cibles or TRIPLES:
        binary = program(given.programmes, target, given.profil)
        licenses = [("LICENSE", read(given.racine, "LICENSE")), ("THIRD-PARTY-NOTICES.txt", notices(target))]
        if target.startswith("linux"):
            name = f"Klaybou-{target}.tar.gz"
            linux(os.path.join(given.sortie, name), [("Klaybou", binary, 0o755), ("install.sh", INSTALL.encode(), 0o755), ("klaybou.png", icon("png"), 0o644), *((f, text, 0o644) for f, text in licenses)])
        else:
            name = f"Klaybou-{target}.zip"
            parts = [("Info.plist", plistlib.dumps(about()), 0o644), ("MacOS/Klaybou", binary, 0o755), ("Resources/klaybou.icns", icon("icns"), 0o644)]
            macos(os.path.join(given.sortie, name), parts + [(f"Resources/{f}", text, 0o644) for f, text in licenses], os.path.join(given.programmes, TRIPLES[target], given.profil))
        print(name, version(), round(os.path.getsize(os.path.join(given.sortie, name)) / 1e6, 1), "Mo")


main()
