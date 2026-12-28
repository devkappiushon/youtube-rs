"""Check local patches against RustSec using their upstream versions.

Run after cargo audit refreshes the advisory database. Cargo's regular lockfile
audit omits path dependencies, so check these packages separately.
"""
from hashlib import sha256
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
# Only the synthetic upstream inventory needs this exception. Audit all
# application locks without exceptions. CI exercises tests/zbus_header.rs.
zbus = Path("vendor/zbus")
if tomllib.loads((zbus / "Cargo.toml").read_text())["package"]["version"] != "5.19.0":
    raise SystemExit("Reassess the zbus backport for RUSTSEC-2026-0724")
parser_hashes = {
    "field_code.rs": "3a91f19b8dba0a0cd05c4ccadfd22aae36900d5bd9a0412195948176efce75f8",
    "fields.rs": "2e91a14c55b5badd6520959b2e6e75af85d9b1c5cabf0935a13e82ff5e386d0d",
    "header.rs": "bd29f86e3d6cbe198141ff24bf718a65d342c49d088d7f8199d2e61ef83c84e9",
}
for name, expected in parser_hashes.items():
    source = (zbus / "src/message" / name).read_text()
    if sha256(source.encode()).hexdigest() != expected:
        raise SystemExit(f"Review zbus backport changes in {name} before auditing")
print("zbus RUSTSEC-2026-0724 backport hashes verified.")

with tempfile.TemporaryDirectory() as directory:
    lock = Path(directory) / "Cargo.lock"
    lock.write_text("\n".join(inventory) + "\n")
    subprocess.run(
        ["cargo", "audit", "--no-fetch", "--file", lock, "--ignore", "RUSTSEC-2026-0724"],
        check=True,
    )

# The upstream version remains flagged even after our two-line backport.
# Require the corrected source as well as the integration test in Linux CI.
source = Path("vendor/glib/src/variant_iter.rs").read_text()
body = source.split("fn impl_get(", 1)[1].split("CStr::from_ptr", 1)[0]
if "let mut p:" not in body or "&mut p," not in body:
    raise SystemExit("GLib backport missing. Review RUSTSEC-2024-0429.")
print("GLib RUSTSEC-2024-0429 backport present.")
