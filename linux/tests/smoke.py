"""Integration test: Python stdlib + Docker Compose, isolated disposable project."""
import json
import argparse
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import uuid
from urllib.error import HTTPError
from urllib.request import Request, build_opener, ProxyHandler

ROOT = Path(__file__).resolve().parents[1]
HTTP = build_opener(ProxyHandler({}))


def run(*args, check=True):
    result = subprocess.run(args, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if check and result.returncode:
        raise RuntimeError(f'{args[:4]}: {result.stderr[-2500:]} {result.stdout[-1000:]}')
    return result.stdout.strip()


def eventually(callback, timeout=120):
    deadline = time.monotonic() + timeout
    last = None
    while time.monotonic() < deadline:
        try:
            value = callback()
            if value:
                return value
        except (OSError, RuntimeError, ValueError, AssertionError) as error:
            last = error
        time.sleep(1)
    raise AssertionError(f'Timeout: {last}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--economico', action='store_true', help='Exercise the opt-in economic preset')
    economical = parser.parse_args().economico
    with socket.socket() as listener:
        listener.bind(('127.0.0.1', 0))
        port = listener.getsockname()[1]
    project = 'valor-idle-smoke-' + uuid.uuid4().hex[:10]
    with tempfile.TemporaryDirectory(prefix='valor-idle-smoke-') as temp:
        override = Path(temp) / 'smoke.json'
        override.write_text(json.dumps({'services': {
            'fixture': {
                'image': 'valor-idle-browser:local',
                'entrypoint': ['python3', '-u', '-c', (ROOT / 'tests/fixture.py').read_text(encoding='utf-8')],
                'networks': ['hub'], 'read_only': True, 'cap_drop': ['ALL'],
                'security_opt': ['no-new-privileges:true'], 'mem_limit': '64m',
                'pids_limit': 32,
                'healthcheck': {'disable': True},
            },
            **{f'browser-{i}': {
                'environment': {'START_URL': f'http://fixture:8000/?slot={i}'},
                'depends_on': {'fixture': {'condition': 'service_started'}},
            } for i in range(1, 5)},
        }}), encoding='utf-8')
        env_before = os.environ.get('HUB_PORT')
        os.environ['HUB_PORT'] = str(port)
        base = ['docker', 'compose', '--project-name', project, '-f', str(ROOT / 'compose.yaml')]
        if economical:
            base.extend(['-f', str(ROOT / 'compose.economico.yaml')])
        base.extend(['-f', str(override)])

        def compose(*args, **kwargs):
            return run(*base, *args, **kwargs)

        def reports():
            return json.loads(compose('exec', '-T', 'browser-1', 'python3', '-c',
                "import urllib.request; print(urllib.request.urlopen('http://fixture:8000/reports').read().decode())"))

        def all_reports():
            current = reports()
            return current if len(current) == 4 else None

        def http(path, headers=None):
            return HTTP.open(Request(f'http://127.0.0.1:{port}{path}', headers=headers or {}), timeout=10)

        browsers = [f'browser-{i}' for i in range(1, 5)]
        try:
            compose('config', '--quiet')
            compose('up', '-d', '--no-build', '--wait', '--wait-timeout', '180')
            ids = compose('ps', '-q').splitlines()
            containers = json.loads(run('docker', 'inspect', *ids))
            volumes = []
            for container in containers:
                service = container['Config']['Labels']['com.docker.compose.service']
                assert container['Config']['User'] not in ('', '0', 'root')
                assert container['HostConfig']['ReadonlyRootfs']
                assert 'ALL' in container['HostConfig']['CapDrop']
                ports = container['NetworkSettings']['Ports'] or {}
                published = [binding for bindings in ports.values() if bindings for binding in bindings]
                if service == 'gateway':
                    assert len(published) == 1 and published[0]['HostIp'] == '127.0.0.1'
                else:
                    assert not published, (service, published)
                if service.startswith('browser-'):
                    assert container['HostConfig']['Memory'] > 0
                    assert container['HostConfig']['PidsLimit'] == 256
                    volumes.append(next(mount['Name'] for mount in container['Mounts']
                                        if mount['Destination'] == '/data/profile'))
            assert len(set(volumes)) == 4
            with http('/') as response:
                assert 'Hub remoto' in response.read().decode()
            for slot in range(1, 5):
                with http(f'/session/{slot}/vnc.html') as response:
                    assert b'noVNC' in response.read()
                with http(f'/session/{slot}/app/ui.js') as response:
                    assert response.status == 200
                with socket.create_connection(('127.0.0.1', port), timeout=10) as connection:
                    connection.sendall((f'GET /session/{slot}/websockify HTTP/1.1\r\n'
                        f'Host: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n'
                        f'Origin: http://127.0.0.1:{port}\r\n'
                        'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n'
                        'Sec-WebSocket-Version: 13\r\n\r\n').encode())
                    received = b''
                    while b'\r\n\r\n' not in received:
                        received += connection.recv(4096)
                    header, payload = received.split(b'\r\n\r\n', 1)
                    assert b'101 Switching Protocols' in header, header
                    while b'RFB ' not in payload and len(payload) < 1024:
                        part = connection.recv(1024)
                        assert part, 'WebSocket closed before RFB banner'
                        payload += part
                    assert b'RFB ' in payload
            for headers in ({'Origin': 'https://untrusted.example'}, {'Host': 'untrusted.example'}):
                try:
                    http('/session/1/websockify', headers)
                except HTTPError as error:
                    assert error.code == 403
                else:
                    raise AssertionError('Origin/Host externo aceito')
            original = eventually(all_reports)
            expected_size = (960, 600) if economical else (1280, 800)
            assert all((value['width'], value['height']) == expected_size and
                       value['reduced_motion'] == economical for value in original.values()), original
            polling = compose('exec', '-T', 'browser-1', 'python3', '-c',
                "from pathlib import Path; "
                "cmds=[p.read_bytes().split(b'\\x00') for p in Path('/proc').glob('[0-9]*/cmdline') "
                "if p.exists()]; "
                "vnc=next(c for c in cmds if c[0] == b'x11vnc'); "
                "print(vnc[vnc.index(b'-wait')+1].decode())")
            assert polling == ('125' if economical else '20'), polling
            print(f'PASS: screen {expected_size}, reduced motion={economical}, VNC polling {polling}ms.', flush=True)
            assert len({value['token'] for value in original.values()}) == 4
            assert all(value['cookie'] == value['token'] for value in original.values())
            print('PASS: HTTP, assets, 4 WebSockets/RFB, loopback, isolamento e fronteiras.', flush=True)

            def persisted(previous):
                current = reports()
                if not all(current.get(key, {}).get('visits', 0) > value['visits']
                           for key, value in previous.items()):
                    return None
                assert all(current[key]['token'] == value['token'] and
                           current[key]['cookie'] == value['cookie'] for key, value in previous.items()), (previous, current)
                return current

            compose('restart', *browsers)
            after_restart = eventually(lambda: persisted(original))
            compose('up', '-d', '--no-deps', '--no-build', '--force-recreate',
                    '--wait', '--wait-timeout', '180', *browsers)
            eventually(lambda: persisted(after_restart))
            print('PASS: cookies e localStorage preservados após restart e recriação nos 4 perfis.', flush=True)

            # Kill one core process and verify the runtime/Compose recover the session.
            target = compose('ps', '-q', 'browser-1')
            before = json.loads(run('docker', 'inspect', target))[0]['RestartCount']
            compose('exec', '-T', 'browser-1', 'python3', '-c',
                "import os, pathlib, signal; "
                "pids=[int(p.name) for p in pathlib.Path('/proc').iterdir() if p.name.isdigit() "
                "and (p/'cmdline').exists() and (p/'cmdline').read_bytes().startswith(b'x11vnc\\x00')]; "
                "assert pids; os.kill(pids[0], signal.SIGTERM)")
            def recovered():
                state = json.loads(run('docker', 'inspect', target))[0]
                return state['RestartCount'] > before and state['State']['Health']['Status'] == 'healthy'
            eventually(recovered)
            print('PASS: reinício automático após falha de componente.', flush=True)
        except BaseException:
            try:
                print('Fixture reports:', reports())
            except (OSError, RuntimeError, ValueError):
                pass
            print(compose('ps', check=False))
            print(compose('logs', '--tail', '8', check=False)[-5000:])
            raise
        finally:
            # Only this test's uniquely named project and freshly created volumes.
            compose('down', '--volumes', '--remove-orphans', check=False)
            if env_before is None:
                os.environ.pop('HUB_PORT', None)
            else:
                os.environ['HUB_PORT'] = env_before


if __name__ == '__main__':
    main()
