"""Validate startup options in ephemeral containers without profiles or a browser."""
import subprocess

def check(settings, valid):
    command = ['docker', 'run', '--rm', '--network', 'none', '--read-only', '--cap-drop', 'ALL',
               '--security-opt', 'no-new-privileges:true']
    for name, value in settings.items():
        command.extend(['-e', f'{name}={value}'])
    command.extend(['--entrypoint', '/opt/hub/start.sh', 'valor-idle-browser:local', '--check-config'])
    result = subprocess.run(command, capture_output=True, text=True, timeout=20)
    assert (result.returncode == 0) == valid, (settings, result.stdout, result.stderr)
    return result.stdout

assert '1280x800' in check({}, True)
assert '960x600' in check({'SCREEN_WIDTH':'960','SCREEN_HEIGHT':'600','VNC_POLL_MS':'125','REDUCED_MOTION':'1'}, True)
for setting in [{'SCREEN_WIDTH':'0'}, {'SCREEN_WIDTH':'6000'}, {'SCREEN_HEIGHT':'480;exit'},
                {'VNC_POLL_MS':'0'}, {'VNC_POLL_MS':'1001'}, {'VNC_POLL_MS':'x'},
                {'REDUCED_MOTION':'true'}]:
    check(setting, False)
print('PASS: defaults, economic values and invalid startup configurations (no profiles/network).')
