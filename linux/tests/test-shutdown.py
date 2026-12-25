"""Stop immediately after a new profile writes storage; do not wait for periodic disk flush."""
import json
from pathlib import Path
import tempfile
import time
import uuid
from smoke import ROOT, run

with tempfile.TemporaryDirectory(prefix='valor-idle-durability-') as temp:
    project = 'valor-idle-durability-' + uuid.uuid4().hex[:10]
    override = Path(temp) / 'override.json'
    override.write_text(json.dumps({'services': {
        'fixture': {
            'image': 'valor-idle-browser:local',
            'entrypoint': ['python3', '-u', '-c', (ROOT / 'tests/fixture.py').read_text(encoding='utf-8')],
            'networks': ['hub'], 'read_only': True, 'cap_drop': ['ALL'],
            'security_opt': ['no-new-privileges:true'], 'mem_limit': '64m',
            'pids_limit': 32, 'healthcheck': {'disable': True},
        },
        'browser-1': {
            'environment': {'START_URL': 'http://fixture:8000/?slot=1'},
            'depends_on': {'fixture': {'condition': 'service_started'}},
        },
    }}), encoding='utf-8')
    base = ['docker', 'compose', '-p', project, '-f', str(ROOT / 'compose.yaml'), '-f', str(override)]
    def compose(*args, **kwargs): return run(*base, *args, **kwargs)
    def reports():
        return json.loads(compose('exec', '-T', 'fixture', 'python3', '-c',
            "import urllib.request; print(urllib.request.urlopen('http://127.0.0.1:8000/reports').read().decode())"))
    def wait_for_report(visits=0):
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline:
            current = reports().get('1')
            if current and current['visits'] > visits:
                return current
            time.sleep(0.1)
        raise AssertionError('Fixture report did not arrive')
    try:
        # No --wait: waiting for a 15s healthcheck would hide a lost initial flush.
        compose('up', '-d', '--no-build', 'browser-1', 'fixture')
        original = wait_for_report()
        compose('stop', 'browser-1')
        compose('start', 'browser-1')
        restored = wait_for_report(original['visits'])
        if restored['token'] != original['token'] or restored['cookie'] != original['cookie']:
            print('\n'.join(line for line in compose('logs', 'browser-1').splitlines() if 'Encerramento:' in line))
        assert restored['token'] == original['token'], 'localStorage lost during immediate graceful stop'
        assert restored['cookie'] == original['cookie'], 'Cookie lost during immediate graceful stop'
        print('PASS: immediate stop/restart preserves the first localStorage and cookie write.')
    finally:
        compose('down', '--volumes', '--remove-orphans', check=False)
