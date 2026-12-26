"""Check local patches against RustSec using their upstream versions.

Run after cargo audit refreshes the advisory database. Cargo's regular lockfile
audit omits path dependencies, so check these packages separately.
"""
from pathlib import Path
import subprocess
import tempfile
import tomllib

inventory = ["version = 3"]
for manifest in sorted(Path("vendor").glob("*/Cargo.toml")):
    package = tomllib.loads(manifest.read_text())["package"]
    inventory.extend([
        "[[package]]",
        f'name = "{package["name"]}"',
        f'version = "{package["version"]}"',
        'source = "registry+https://github.com/rust-lang/crates.io-index"',
    ])
if len(inventory) == 1:
    raise SystemExit("No vendored packages found")
with tempfile.TemporaryDirectory() as directory:
    lock = Path(directory) / "Cargo.lock"
    lock.write_text("\n".join(inventory) + "\n")
    subprocess.run(["cargo", "audit", "--no-fetch", "--file", lock], check=True)

# The upstream version remains flagged even after our two-line backport.
# Require the corrected source as well as the integration test in Linux CI.
source = Path("vendor/glib/src/variant_iter.rs").read_text()
body = source.split("fn impl_get(", 1)[1].split("CStr::from_ptr", 1)[0]
if "let mut p:" not in body or "&mut p," not in body:
    raise SystemExit("GLib backport missing. Review RUSTSEC-2024-0429.")
print("GLib RUSTSEC-2024-0429 backport present.")
