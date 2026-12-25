#!/bin/bash
set -euo pipefail
xdpyinfo -display "$DISPLAY" >/dev/null 2>&1
python3 - <<'PY'
import socket
import urllib.request
with socket.create_connection(('127.0.0.1', 5900), timeout=2) as connection:
    assert connection.recv(12).startswith(b'RFB ')
with urllib.request.urlopen('http://127.0.0.1:6080/vnc.html', timeout=2) as response:
    assert response.status == 200
PY
