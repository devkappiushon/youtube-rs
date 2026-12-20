"""Collect declared licenses and bundled notices for the current Cargo target."""
import json
import subprocess
from pathlib import Path

host = next(line.split()[1] for line in subprocess.check_output(
    ["rustc", "-vV"], text=True).splitlines() if line.startswith("host:"))
metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", host
]))
records = {}
missing = []
lines = ["youtube-rs dependency inventory for " + host,
         "Includes Rust build and development dependencies.",
         "Native components and sources are listed in THIRD_PARTY.md.", ""]
# These resources are compiled into the binary outside Cargo's package inventory.
for notice in [Path("NOTICE"), *sorted(Path("assets/fonts").glob("LICENSE-*.txt"))]:
    lines.extend(["", "=" * 72, notice.as_posix(), "", notice.read_text(encoding="utf-8").strip()])
for bundle in sorted(Path("assets/ejs").glob("*.js")):
    text = bundle.read_text(encoding="utf-8")
    header, end, _ = text.partition("*/")
    if not end or not header.startswith("/*!") or "SPDX-License-Identifier" not in header:
        raise ValueError(f"Review the license header in {bundle}")
    lines.extend(["", "=" * 72, bundle.as_posix(), "", header + end])

for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
    name = package["name"] + " " + package["version"]
    root = Path(package["manifest_path"]).parent
    files = {f for f in root.iterdir() if f.is_file() and
             f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"))}
    if package["license_file"]:
        files.add(root / package["license_file"])
    lines.append(f"{name} | {package['license'] or 'see license file'} | {package['repository'] or ''}")
    if not files:
        missing.append(name)
    for f in sorted(files):
        body = f.read_text(encoding="utf-8", errors="replace").strip()
        records.setdefault(body, []).append(f"{name} ({f.name})")

lines.extend(["", "No top-level notice file found. Check these packages separately:", *missing])
for body, names in records.items():
    lines.extend(["", "=" * 72, *names, "", body])
dest = Path("dist/THIRD_PARTY.txt")
dest.parent.mkdir(exist_ok=True)
dest.write_text("\n".join(lines) + "\n", encoding="utf-8")
print(f"{dest}: {len(metadata['packages'])} packages, {len(missing)} without top-level notices")
