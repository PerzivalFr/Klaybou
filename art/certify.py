import hashlib
import os
import sys

root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
lines = []
for name in sorted(os.listdir(os.path.join(root, "extensions"))):
    folder, sha = os.path.join(root, "extensions", name), hashlib.sha256()
    for file in sorted(os.listdir(folder)):
        with open(os.path.join(folder, file), "rb") as f:
            data = f.read()
        if not file.endswith(".png"):
            data = data.replace(b"\r", b"")
        sha.update(f"{file}\n{len(data)}\n".encode() + data)
    lines.append(f"{name} {sha.hexdigest()}\n")
with open(os.path.join(root, "art", "certified.txt"), "w", newline="\n") as f:
    f.writelines(lines)
print("".join(lines), end="")
