"""Give Chromium's main process time to flush the profile before removing its display."""
import os
from pathlib import Path
import subprocess
import time

browser_pids = []
for command in Path('/proc').glob('[0-9]*/cmdline'):
    try:
        # Chromium may flatten argv into one process title, replacing NULs.
        title = command.read_bytes().replace(b'\0', b' ')
        executable = Path(os.readlink(command.parent / 'exe')).name
        if (executable == 'chromium' and b' --user-data-dir=/data/profile ' in title
                and b' --type=' not in title):
            pid = int(command.parent.name)
            browser_pids.append(pid)
    except (FileNotFoundError, ProcessLookupError, PermissionError):
        pass

deadline = time.monotonic() + 8
print(f'Encerramento: {len(browser_pids)} processo(s) principal(is) Chromium.', flush=True)
if browser_pids:
    # Ask the window manager to close Chromium normally before killing groups.
    try:
        result = subprocess.run(['wmctrl', '-x', '-c', 'chromium'], timeout=2,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
        print(f'Encerramento: pedido WM_CLOSE retornou {result.returncode}.', flush=True)
    except (OSError, subprocess.TimeoutExpired):
        pass
while browser_pids and time.monotonic() < deadline:
    remaining = []
    for pid in browser_pids:
        try:
            state = Path(f'/proc/{pid}/stat').read_text().rsplit(')', 1)[1].split()[0]
            if state != 'Z':
                remaining.append(pid)
        except FileNotFoundError:
            pass
    browser_pids = remaining
    if browser_pids:
        time.sleep(0.1)
print(f'Encerramento: {len(browser_pids)} processo(s) ainda ativo(s) após aguardar.', flush=True)
