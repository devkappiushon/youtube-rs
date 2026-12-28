"""Collect declared licenses and bundled notices for the current Cargo target."""
import argparse
import json
import subprocess
from pathlib import Path

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--target", help="Cargo target triple (defaults to host)")
parser.add_argument("--output", type=Path, default=Path("dist/THIRD_PARTY.txt"))
args = parser.parse_args()
host = args.target or next(line.split()[1] for line in subprocess.check_output(
    ["rustc", "-vV"], text=True).splitlines() if line.startswith("host:"))
metadata = json.loads(subprocess.check_output([
    "cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", host
]))
supplements = Path("packaging/licenses")
index = json.loads((supplements / "index.json").read_text(encoding="utf-8"))
nested = {
    "epaint_default_fonts": ["fonts/OFL.txt", "fonts/UFL.txt", "fonts/Hack-Regular.txt",
                             "fonts/egui-icons.txt", "fonts/emoji-icon-font-mit-license.txt"],
    "openh264-sys2": ["upstream/LICENSE"],
    "rquickjs-sys": ["quickjs/LICENSE", "vendor/wasi-libc/NOTICE.md"],
}
records = {}
missing = []
lines = ["Rsht (youtube-rs) dependency inventory for " + host,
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
    if package["source"] == "registry+https://github.com/rust-lang/crates.io-index":
        files.update(root / path for path in nested.get(package["name"], []))
        if name in index:
            entry = index[name]
            lines.append("    Supplemental notices from " + entry["source"])
            files.update(supplements / path for path in entry["files"])
        lines.append(f"    Source: https://crates.io/api/v1/crates/{package['name']}/{package['version']}/download")
    if not files:
        missing.append(name)
    for f in sorted(files):
        body = f.read_text(encoding="utf-8", errors="replace").strip()
        if not body:
            raise ValueError(f"Empty notice in {f}")
        records.setdefault(body, []).append(f"{name} ({f.name})")

# Include the pinned SDK notices only where that binary ships.
if "windows" in host:
    for component in ("mpv", "ffmpeg", "openssl", "freetype"):
        for path in sorted((Path("packaging/native") / component).iterdir()):
            records.setdefault(path.read_text(encoding="utf-8").strip(), []).append(str(path))

if missing:
    lines.extend(["", "No notice collected. Check these packages separately:", *missing])
for body, names in records.items():
    lines.extend(["", "=" * 72, *names, "", body])
dest = args.output
dest.parent.mkdir(exist_ok=True)
dest.write_text("\n".join(lines) + "\n", encoding="utf-8")
print(f"{dest}: {len(metadata['packages'])} packages, {len(missing)} without collected notices")
