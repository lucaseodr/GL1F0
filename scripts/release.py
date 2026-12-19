"""Build and verify a Windows installer and portable release. Python 3.11+, Git and the Windows SDK."""
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
from hashlib import sha256
import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["package"]["version"]
NAME = f"GL1F0-{VERSION}"
CARGO_FLAGS = ["--release", "--workspace", "--all-features", "--locked"]


def check(value, reason):
    if not value:
        raise RuntimeError(reason)


def archive(path, prefix, entries):
    with ZipFile(path, "x") as z:
        for name, data in sorted(entries.items()):
            check(not name.startswith("/") and "\\" not in name and ".." not in name.split("/"), name)
            info = ZipInfo(f"{prefix}/{name}", (2026, 1, 1, 0, 0, 0))
            z.writestr(info, data, compress_type=ZIP_DEFLATED, compresslevel=9)
    with ZipFile(path) as z:
        check(len(z.namelist()) == len(entries) and z.testzip() is None, "Invalid ZIP")
        for name, data in entries.items():
            check(z.read(f"{prefix}/{name}") == data, name)


def dependencies(metadata, source, portable):
    """Bundle the exact resolved crate archives for this target plus their notices."""
    index = []
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text("utf-8"))
    checksums = {(p["name"], p["version"]): p["checksum"] for p in lock["package"] if "checksum" in p}
    for package in metadata["packages"]:
        if package["source"] is None:
            continue
        folder = Path(package["manifest_path"]).parent
        crate = folder.parent.parent.parent / "cache" / folder.parent.name / (folder.name + ".crate")
        data = crate.read_bytes()
        expected = checksums[package["name"], package["version"]]
        check(sha256(data).hexdigest() == expected, f"Checksum mismatch for {crate}")
        source["crates/" + crate.name] = data
        notices = [p for p in folder.iterdir() if p.is_file() and
                   p.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "COPYRIGHT"))]
        check(notices, f"License missing for {package['name']}")
        for p in notices:
            portable[f"Licenses/{folder.name}/{p.name}"] = p.read_bytes()
        index.append(f"{folder.name}    {package['license']}")
    portable["Licenses/INDEX.txt"] = ("\n".join(sorted(index)) + "\n").encode()


def compiler():
    choices = [os.environ.get("ISCC"), ROOT / ".tools/inno/ISCC.exe",
               shutil.which("iscc"), Path(os.environ.get("ProgramFiles(x86)", "C:/Program Files (x86)")) /
               "Inno Setup 6/ISCC.exe"]
    for exe in choices:
        if exe and Path(exe).is_file():
            return Path(exe).resolve()
    raise RuntimeError("Install Inno Setup 6.7.4 or set ISCC to the compiler path")


def setup(folder, stage, art, isolated=False):
    options = ["/DIsolatedTest=1"] if isolated else []
    subprocess.run([compiler(), "/Q", f"/DVersion={VERSION}", f"/DSourceDir={folder}",
                    f"/DArt={art}", f"/O{stage}", *options, ROOT / "installer/GL1F0.iss"], check=True)
    path = stage / f"{NAME}-setup-x64.exe"
    check(path.is_file() and path.stat().st_size > 0, "Missing setup")
    return path


def artwork(stage, output):
    art = stage / "art"
    art.mkdir()
    icon = next(Path(m["out_dir"]) / "studio.ico" for m in map(json.loads, output.splitlines())
                if m["reason"] == "build-script-executed" and m["package_id"].startswith("path+")
                and (Path(m["out_dir"]) / "studio.ico").is_file())
    shutil.copyfile(icon, art / "studio.ico")
    subprocess.run(["cargo", "run", "--locked", "--release", "-p", "glifo-create", "--example",
                    "branding", "--", art], check=True)
    return art


def verify_windows(folder, *, installer=False, signed=False):
    flags = (["-Installer"] if installer else []) + (["-Signed"] if signed else [])
    subprocess.run(["powershell.exe", "-NoProfile", "-File", ROOT / "scripts/check-windows.ps1",
                    "-Folder", folder, "-Version", VERSION, *flags], check=True)


def finalize_setup(dist, signed):
    verify_windows(signed, installer=True, signed=True)
    filename = f"{NAME}-setup-x64.exe"
    manifest = dist / f"{NAME}-SHA256SUMS.txt"
    entries = manifest.read_text("utf-8").splitlines()
    files = [f"{NAME}-windows-x64.zip", f"{NAME}-source.zip", filename]
    for entry, name in zip(entries, files, strict=True):
        check(entry == f"{sha256((dist / name).read_bytes()).hexdigest()}  {name}",
              f"Release file changed before setup signing: {name}")
    shutil.copyfile(signed / filename, dist / filename)
    entries[-1] = f"{sha256((dist / filename).read_bytes()).hexdigest()}  {filename}"
    manifest.write_text("\n".join(entries) + "\n", encoding="utf-8", newline="\n")


def build(dist, offline, installer=True, test_installer=False, signed=None):
    os.chdir(ROOT)
    check(sys.platform == "win32", "Build on Windows x64")
    if (ROOT / ".tools/cargo/bin/cargo.exe").is_file():
        os.environ["CARGO_HOME"] = str(ROOT / ".tools/cargo")
        os.environ["RUSTUP_HOME"] = str(ROOT / ".tools/rustup")
        os.environ["PATH"] = str(ROOT / ".tools/cargo/bin") + os.pathsep + os.environ["PATH"]
    check(f"host: {TARGET}" in subprocess.check_output(["rustc", "-vV"], text=True), TARGET)
    check(os.environ.get("CARGO_BUILD_TARGET", TARGET) == TARGET, "Unexpected Cargo target")
    if offline:
        os.environ["CARGO_NET_OFFLINE"] = "true"
    os.environ["CARGO_TARGET_DIR"] = str(ROOT / "target")
    # Keep paths from the build host out of Rust diagnostics and MSVC debug records.
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    flags = [f"--remap-path-prefix={ROOT}=/glifo",
             f"--remap-path-prefix={cargo}=/cargo",
             "-Clink-arg=/PDBALTPATH:%_PDB%"]
    os.environ["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    os.environ.pop("GLIFO_PANEL_FIXTURE", None)
    os.environ.pop("GLIFO_TEST_LANGUAGE", None)
    if signed:
        verify_windows(signed, signed=True)
    dist.mkdir(exist_ok=True, parents=True)
    names = [NAME, f"{NAME}-windows-x64.zip", f"{NAME}-source.zip", f"{NAME}-SHA256SUMS.txt"]
    if installer:
        names.append(f"{NAME}-setup-x64.exe")
    for n in names:
        check(not (dist / n).exists(), f"Output already exists: {dist / n}")
    subprocess.run(["cargo", "test", *CARGO_FLAGS], check=True)
    build_log = subprocess.check_output(["cargo", "build", *CARGO_FLAGS, "--message-format=json"])
    for script in ["tests/mcp.py", "creator/tests/bridge.py"]:
        subprocess.run([sys.executable, script], check=True)
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--all-features",
                                              "--format-version", "1", "--filter-platform", TARGET]))
    tracked = subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0")
    scenes = {
        "assets/scenes/Ronin.glifo": "90e3eaebdc88cafefc1afa52e65b422135e42d3df39c1b01cce35616fb11311d",
        "assets/scenes/Six Seven.glifo": "193261ec068f401048bdfdd1ae8be37a5d7c5fdc3102f4fa901724e0aa22c222",
    }
    check({n for n in tracked if n.lower().endswith(".glifo")} == set(scenes), "Unexpected scene assets")
    check(not any(n.lower().endswith((".pfx", ".p12", ".gif")) or
                  n.startswith((".tools/", "Wallpapers/", "Scenes/")) for n in tracked),
          "Unexpected private file in source tree")
    source = {n: Path(n).read_bytes() for n in tracked if n and not n.startswith(("dist/", "target/"))}
    check(tomllib.loads((ROOT / "creator/Cargo.toml").read_text("utf-8"))["package"]["version"] == VERSION,
          "Creator version mismatch")
    portable = {n: source[n] for n in ("LICENSE", "COPYRIGHT")}
    for exe in ["glifo", "glifo-create", "glifo-mcp"]:
        filename = "GL1F0-Studio.exe" if exe == "glifo" else exe + ".exe"
        binary = signed / filename if signed else ROOT / "target/release" / (exe + ".exe")
        portable[filename] = binary.read_bytes()
    for n, expected in scenes.items():
        check(sha256(source[n]).hexdigest() == expected and source[n] in portable["GL1F0-Studio.exe"],
              f"Missing or unexpected built-in artwork: {n}")
    for file in ["Biblioteca", "Studio", "Preferencias", "Playlists", "Panorama", "Visual",
                 "Interacao", "Colecao"]:
        portable[f"Guia/{file}.png"] = source[f"docs/{file}.png"]
    portable["Guia/studio.md"] = source["docs/studio.md"]
    portable["LEIA-ME.txt"] = source["docs/portable.txt"].replace(b"@VERSION@", VERSION.encode())
    for n in tracked:
        if n.startswith("presets/") and n.endswith(".json"):
            portable["Presets/" + Path(n).name] = source[n]
    demo = source["presets/Constelacao.glifo-project"]
    for n in ("Studio", "Constelacao"):
        portable[f"Wallpapers/{n}.glifo-project"] = demo
    dependencies(meta, source, portable)
    with tempfile.TemporaryDirectory(dir=dist) as tmp:
        stage = Path(tmp)
        archive(stage / names[1], "GL1F0-Studio", portable)
        archive(stage / names[2], NAME + "-source", source)
        for n, data in portable.items():
            file = stage / NAME / n
            file.parent.mkdir(exist_ok=True, parents=True)
            file.write_bytes(data)
        verify_windows(stage / NAME, signed=bool(signed))
        if installer:
            art = artwork(stage, build_log)
            setup(stage / NAME, stage, art)
            verify_windows(stage, installer=True)
            if test_installer:
                from test_installer import verify
                verify(stage / NAME, art)
        artifacts = names[1:3] + names[4:]
        checksums = "".join(f"{sha256((stage / n).read_bytes()).hexdigest()}  {n}\n" for n in artifacts)
        (stage / names[3]).write_text(checksums, encoding="utf-8", newline="\n")
        for n in names:
            (stage / n).rename(dist / n)
    print(checksums, end="")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    parser.add_argument("--offline", action="store_true")
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--portable-only", action="store_true")
    group.add_argument("--test-installer", action="store_true")
    signing = parser.add_mutually_exclusive_group()
    signing.add_argument("--signed-binaries", type=Path)
    signing.add_argument("--finalize-signed-setup", type=Path)
    args = parser.parse_args()
    if args.finalize_signed_setup:
        finalize_setup(args.out.resolve(), args.finalize_signed_setup.resolve())
    else:
        build(args.out.resolve(), args.offline, not args.portable_only, args.test_installer,
              args.signed_binaries.resolve() if args.signed_binaries else None)
