"""Compare a packaged arm64 ZIP with pinned Homebrew bottles on any host."""
import argparse
import concurrent.futures
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess
import tarfile
import zipfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def identity(data):
    # install_name_tool and codesign rewrite load commands and signatures.
    # Match the linker UUID and every file-backed __TEXT section separately.
    magic, cpu, _, kind, count = struct.unpack_from("<5I", data)
    if (magic, cpu, kind) != (0xfeedfacf, 0x100000c, 6):
        raise ValueError("Expected an arm64 Mach-O dylib")
    pos = 32
    sections = {}
    uuid = None
    for _ in range(count):
        cmd, size = struct.unpack_from("<II", data, pos)
        if cmd == 0x1b:
            uuid = data[pos+8:pos+24].hex()
        if cmd == 0x19 and data[pos+8:pos+24].rstrip(b"\0") == b"__TEXT":
            for i in range(struct.unpack_from("<I", data, pos+64)[0]):
                base = pos+72+80*i
                name = data[base:base+16].rstrip(b"\0").decode()
                length, offset = struct.unpack_from("<QI", data, base+40)
                if offset+length > len(data):
                    raise ValueError("Truncated section")
                sections[name] = sha(data[offset:offset+length])
        pos += size
    if not uuid or "__text" not in sections:
        raise ValueError("Missing Mach-O identity")
    return uuid, sha(json.dumps(sections, sort_keys=True).encode())


def compare(task):
    formula, libs = task
    digest = pins[formula]
    url = f"https://ghcr.io/v2/homebrew/core/{formula.replace('@', '/')}/blobs/sha256:{digest}"
    bottle = args.cache / digest
    if not bottle.exists():
        subprocess.run(["curl", "-fsSL", "--proto", "=https", "--retry", "2",
                        "--max-time", "150", "-H", "Authorization: Bearer QQ==",
                        url, "-o", bottle], check=True)
    if sha(bottle.read_bytes()) != digest:
        raise ValueError(f"Bottle checksum mismatch for {formula}")
    with tarfile.open(bottle) as tf:
        candidates = [m for m in tf if m.isfile() and m.name.endswith(".dylib")]
        for name, version, bundled in libs:
            matches = []
            for m in candidates:
                if m.name.startswith(f"{formula}/{version}/") and Path(m.name).name == name:
                    original = tf.extractfile(m).read()
                    if identity(original) == identity(bundled):
                        matches.append((m.name, sha(original)))
            if len(matches) != 1:
                raise ValueError(f"{name} has {len(matches)} matches")
            yield (name, sha(bundled), *identity(bundled), *matches[0], url)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ["archive", "cache"]:
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    args.cache.mkdir(exist_ok=True)
    pins = {}
    for line in Path(__file__).with_name("arm64-sequoia.tsv").read_text().splitlines():
        formula, digest, _ = line.split("\t")
        if not re.fullmatch("[a-f0-9]{64}", digest):
            raise ValueError(formula)
        pins[formula] = digest
    jobs = {}
    with zipfile.ZipFile(args.archive) as z:
        prefix, = [s.removesuffix("Resources/native/libraries.json") for s in z.namelist()
                   if s.endswith("/Contents/Resources/native/libraries.json")]
        inventory = json.loads(z.read(prefix+"Resources/native/libraries.json"))
        actual = {s.removeprefix(prefix+"Frameworks/") for s in z.namelist()
                  if s.startswith(prefix+"Frameworks/") and s.endswith(".dylib")}
        if not actual or actual != inventory.keys():
            raise SystemExit("Library inventory does not match Frameworks")
        for name, (info,) in inventory.items():
            formula = info["formula"]
            if not re.fullmatch(r"[a-z0-9@.+_-]+", formula):
                raise ValueError(formula)
            jobs.setdefault(formula, []).append((name, info["version"], z.read(prefix+"Frameworks/"+name)))
    rows, errors = [], []
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        tasks = {pool.submit(lambda item: list(compare(item)), item): item[0] for item in jobs.items()}
        for task in concurrent.futures.as_completed(tasks):
            try:
                rows.extend(task.result())
            except Exception as exc:
                errors.append(f"{tasks[task]} {exc!r}")
    print("library\tbundled_sha256\tuuid\ttext_sections_sha256\tbottle_member\toriginal_sha256\tbottle_url")
    for row in sorted(rows):
        print(*row, sep="\t")
    if errors:
        raise SystemExit("\n".join(errors))
