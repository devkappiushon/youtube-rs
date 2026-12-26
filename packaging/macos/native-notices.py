"""Record bundled libraries before signing, including Homebrew source metadata."""
import json
import re
import subprocess
import sys
from pathlib import Path

contents = Path(sys.argv[1]) / "Contents"
dest = contents / "Resources" / "native"
dest.mkdir(exist_ok=True)
formulae = json.loads(subprocess.check_output(["brew", "info", "--json=v2", "--installed"]))["formulae"]
cellar = Path(subprocess.check_output(["brew", "--cellar"], text=True).strip())
libraries = {p.name: [] for p in (contents / "Frameworks").rglob("*.dylib")}
if not libraries:
    raise SystemExit("No bundled libraries found")
for formula in formulae:
    for installed in formula["installed"]:
        keg = cellar / formula["name"] / installed["version"]
        matched = sorted({p.name for p in keg.rglob("*.dylib")} & libraries.keys())
        if not matched:
            continue
        recipe = keg / ".brew" / f"{formula['name']}.rb"
        receipt = keg / "INSTALL_RECEIPT.json"
        head = None
        if receipt.is_file():
            head = json.loads(receipt.read_text()).get("source", {}).get("tap_git_head")
        local_recipe = None
        if recipe.is_file():
            local_recipe = f"{keg.parent.name}-{keg.name}.rb"
            (dest / local_recipe).write_bytes(recipe.read_bytes())
        current = installed["version"].split("_")[0] == formula["versions"]["stable"]
        for name in matched:
            libraries[name].append({
                "formula": formula["full_name"], "version": installed["version"],
                "license": formula.get("license") if current else None,
                "source": formula["urls"].get("stable") if current else None,
                "installed_recipe": local_recipe,
                "tap_git_head": head if re.fullmatch("[0-9a-f]{40}", head or "") else None,
            })
        for f in keg.iterdir():
            if f.is_file() and f.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "COPYRIGHT")):
                (dest / f"{keg.parent.name}-{keg.name}-{f.name}").write_bytes(f.read_bytes())
(dest / "libraries.json").write_text(json.dumps(libraries, indent=2) + "\n")
for lib, matches in libraries.items():
    if len(matches) != 1 or not all(matches[0][k] for k in ("license", "source", "installed_recipe")):
        print(f"::warning::Review source and licensing manually for {lib}")
