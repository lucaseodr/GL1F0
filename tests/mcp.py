"""End-to-end stdio test. Build glifo-mcp and glifo-create in release mode first."""
import base64
import json
from pathlib import Path
import subprocess
import tempfile

BIN = Path(__file__).resolve().parents[1] / 'target' / 'release'
META = {'io.modelcontextprotocol/protocolVersion': '2026-07-28',
        'io.modelcontextprotocol/clientCapabilities': {}}


def run(root):
    with subprocess.Popen([BIN / 'glifo-mcp.exe', '--workspace', root],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          encoding='utf-8') as proc:
        counter = 0

        def rpc(method, **params):
            nonlocal counter
            counter += 1
            req = dict(jsonrpc='2.0', method=method, params=params)
            if not method.startswith('notifications/'):
                req['id'] = counter
            print(json.dumps(req), file=proc.stdin, flush=True)
            if 'id' in req:
                res = json.loads(proc.stdout.readline())
                assert res['id'] == counter and 'result' in res, res
                return res['result']

        def call(name, fail=False, **args):
            result = rpc('tools/call', name=name, arguments=args)
            assert result['isError'] == fail, result
            c = result['content'][0]
            if fail:
                return
            if c['type'] == 'image':
                return base64.b64decode(c['data'], validate=True)
            return json.loads(c['text'])

        assert rpc('initialize', protocolVersion='2025-11-25')['capabilities'] == {'tools': {}}
        rpc('notifications/initialized')
        assert rpc('server/discover', _meta=META)['resultType'] == 'complete'
        names = {item['name'] for item in rpc('tools/list', _meta=META)['tools']}
        assert {'get_project', 'import_media', 'add_layer', 'save_project'} <= names
        call('create_project', duration_ms=1200)
        call('add_layer', kind='stars')
        call('add_layer', kind='text', source='GL1F0', pose={'x': -10})
        call('add_effect', index=1, effect='float')
        call('set_palette', index=1, color=0x79f2c2)
        call('update_layer', index=1, pose={'y': 4})
        call('add_keyframe', index=1, ms=600, pose={'x': 20})
        call('save_project', file='teste.glifo-project')
        before = call('get_project')['project']
        assert before['layers'][1]['pose']['x'] == -10
        call('save_project', fail=True, file='teste.glifo-project')
        call('add_keyframe', fail=True, index=1, ms=1200, pose={})
        call('import_media', fail=True, file='../secret.gif')
        call('add_layer', fail=True, kind='clip', source='C:\\media.glifo')
        call('update_layer', fail=True, index=1, pose={'scale': -10})
        assert call('get_project')['project'] == before
        image = call('get_preview', ms=0)
        assert image.startswith(b'\x89PNG') and image != call('get_preview', ms=600)
        (root / 'teste.png').write_bytes(image)
        call('import_media', file='teste.png')
        call('move_layer', index=2, to=0)
        call('remove_layer', index=0)
        assert call('export_wallpaper', file='teste.glifo')['frames'] == 36
        assert (root / 'teste.glifo').read_bytes()[:6] == b'GLIFO\x01'
        call('create_project')
        call('open_project', file='teste.glifo-project')
        assert call('get_project')['project'] == before
        print('MCP OK', len(names), 'tools', call('get_performance'))
        proc.stdin.close()
        assert proc.wait(timeout=5) == 0


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(tmp))
