"""Compile a test-only installer with no registry entries, shortcuts or auto-launch."""
import json
import subprocess
import tempfile
import time
from pathlib import Path
from release import setup, check, NAME


def verify(folder, art):
    with tempfile.TemporaryDirectory() as temp:
        base = Path(temp).resolve()
        app = base / "My apps" / "GL1F0"
        data = base / "Minhas criações"
        portable = base / "Portable"
        files = portable / "Wallpapers"
        files.mkdir(parents=True)
        source = files / "Studio.glifo-project"
        source.write_text('{"version":1,"duration_ms":2000,"layers":[]}', encoding="utf-8")
        (files / "example.glifo").write_bytes(b"fixture")
        (files / "unrelated.exe").write_bytes(b"not a wallpaper")
        exe = setup(folder, base, art, isolated=True)
        flags = ["/VERYSILENT", "/SP-", "/SUPPRESSMSGBOXES", "/NORESTART"]
        args = [exe, *flags, f"/DIR={app}", f"/DATADIR={data}", f"/TESTPORTABLE={portable}"]
        subprocess.run([*args, "/LANG:es"], check=True, timeout=90)
        check((app / "GL1F0.installed").read_text("utf-8-sig").strip() == str(data), "Data marker")
        check(not (app / "Wallpapers").exists(), "Projects in application folder")
        check(not (app / "Presets").exists(), "Presets in application folder")
        check((data / "Presets/Neon orbital.json").exists(), "Missing presets")
        check((data / "Wallpapers/example.glifo").is_file(), "Missing import")
        check(not (data / "Wallpapers/unrelated.exe").exists(), "Unexpected import")
        project = data / "Wallpapers/Studio.glifo-project"
        check(project.read_bytes() == source.read_bytes(), "Portable project overwritten")
        request = {"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                   "params": {"name": "get_project", "arguments": {}}}
        result = subprocess.run([app / "glifo-mcp.exe"], input=json.dumps(request) + "\n",
                                capture_output=True, text=True, encoding="utf-8", check=True, timeout=20)
        text = json.loads(result.stdout)["result"]["content"][0]["text"]
        check(json.loads(text)["project"]["duration_ms"] == 2000, "MCP opened a different project")
        project.write_bytes(b"edited locally")
        for language in ("en", "pt"):
            subprocess.run([*args, f"/LANG:{language}"], check=True, timeout=90)
            check(project.read_bytes() == b"edited locally", "Update lost edits")
        subprocess.run([app / "unins000.exe", *flags], timeout=90, check=True)
        for _ in range(60):
            if not (app / "unins000.exe").exists():
                break
            time.sleep(0.1)
        check(not (app / "GL1F0-Studio.exe").exists(), "Player left behind")
        check(not (app / "GL1F0.installed").exists(), "Marker left behind")
        check(project.read_bytes() == b"edited locally", "Uninstaller lost edits")
        print("Setup OK: install, migration, MCP, update and removal")


if __name__ == "__main__":
    import sys
    verify(Path(sys.argv[1]).resolve() / NAME, Path(sys.argv[2]).resolve())
