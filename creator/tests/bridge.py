"""Offline integration test. The loopback responder checks the actual outgoing payload."""
import json
import os
import subprocess
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

root = Path(__file__).resolve().parents[2]
exe = root / "target/release/glifo-create.exe"
requests = []


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        requests.append(body)
        recipe = {"palette": ["#224466", "#aaffff"], "gamma": 0.8}
        if len(requests) == 3:
            recipe["art"] = [[" + ", "+@+", " + "], [" * ", "*M*", " * "]]
        data = json.dumps({"choices": [{"message": {"content": json.dumps(recipe)}}]}).encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


with HTTPServer(("127.0.0.1", 0), Handler) as server, tempfile.TemporaryDirectory() as tmp:
    threading.Thread(target=server.serve_forever, daemon=True).start()
    env = dict(os.environ, GLIFO_AI_KEY="", GLIFO_AI_MODEL="demo",
               GLIFO_AI_URL=f"http://127.0.0.1:{server.server_port}/v1/chat/completions")
    for i, flag in enumerate(["--ai", "--vision", "--ai"]):
        media = "-" if i == 2 else root / "docs/painel.png"
        output = Path(tmp) / f"test{i}.glifo"
        subprocess.run([exe, media, output, flag, "azul"], env=env, check=True, timeout=15)
        assert output.read_bytes().startswith(b"GLIFO\x01")
        assert output.with_suffix(".json").is_file()
    assert isinstance(requests[0]["messages"][1]["content"], str)
    assert "data:image" not in json.dumps(requests[0])
    assert requests[1]["messages"][1]["content"][1]["image_url"]["url"].startswith("data:image/png;base64,")
    assert all(r["model"] == "demo" for r in requests)
    server.shutdown()
    print("OK: text only, optional vision, prompt without input")
