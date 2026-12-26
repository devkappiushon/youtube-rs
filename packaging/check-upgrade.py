"""Stage beta.5 and candidate packages on the native host, outside the user profile."""
from hashlib import sha256
from pathlib import Path
import os
import subprocess
import sys
import tempfile
import zipfile

run = lambda *cmd: subprocess.run(cmd, check=True)
baseline = Path(sys.argv[1]).resolve()
candidate = Path(sys.argv[2]).resolve()
checks = {name: digest for digest, name in (
    line.split() for line in Path(__file__).with_name("beta.5.sha256").read_text().splitlines()
)}


def digest(file):
    return sha256(file.read_bytes()).hexdigest()


def pair(name):
    old = baseline / name
    if digest(old) != checks[name]:
        raise SystemExit(f"Invalid beta.5 package: {name}")
    return old, candidate / name


def verify(file, expected):
    if digest(file) != digest(expected):
        raise SystemExit(f"Installed file mismatch: {file}")


def stage(root):
    if sys.platform == "win32":
        for archive in pair("youtube-rs-windows-x86_64.zip"):
            with zipfile.ZipFile(archive) as package:
                package.extractall(root)
            if not (root / "portable.txt").exists():
                raise SystemExit("Missing portable marker")
        verify(root / "youtube-rs.exe", candidate / "target/release/youtube-rs.exe")
        if os.getenv("RUNNER_ENVIRONMENT") == "github-hosted":
            install = root / "installed"
            for setup in pair("youtube-rs-setup-x86_64.exe"):
                run(setup, "/S", f"/D={install}")
                if not (install / "youtube-rs.exe").is_file():
                    raise SystemExit("NSIS installation failed")
            for file in ["youtube-rs.exe", "libmpv-2.dll", "THIRD_PARTY.txt"]:
                verify(install / file, root / file)
    elif sys.platform == "darwin":
        for i, archive in enumerate(pair("youtube-rs-macos-arm64.zip")):
            folder = root / str(i)
            run("ditto", "-xk", archive, folder)
            app, = folder.glob("*.app")
            run("codesign", "--verify", "--deep", "--strict", app)
            if i:
                if app.name != previous:
                    raise SystemExit("Upgrade would install a second app")
                verify(app / "Contents/MacOS/youtube-rs", candidate / "dist" / app.name / "Contents/MacOS/youtube-rs")
            previous = app.name
        run("hdiutil", "verify", candidate / "youtube-rs-macos-arm64.dmg")
    elif sys.platform == "linux":
        for archive in pair("youtube-rs-linux-x86_64.tar.gz"):
            run("tar", "xzf", archive, "-C", root)
        binary = candidate / "target/release/youtube-rs"
        verify(root / "youtube-rs-linux-x86_64/youtube-rs", binary)
        old, new = pair("youtube-rs-linux-x86_64.deb")
        versions = []
        for package in [old, new]:
            versions.append(subprocess.check_output(["dpkg-deb", "-f", package, "Version"], text=True).strip())
            run("dpkg-deb", "-x", package, root)
        run("dpkg", "--compare-versions", versions[0], "lt", versions[1])
        verify(root / "usr/bin/youtube-rs", binary)
    else:
        raise SystemExit("Unsupported host")


with tempfile.TemporaryDirectory() as directory:
    stage(Path(directory))
print("Package checks passed on", sys.platform)
