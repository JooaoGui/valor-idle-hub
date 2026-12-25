#!/bin/bash
set -Eeuo pipefail
umask 077

width=${SCREEN_WIDTH:-1280}
height=${SCREEN_HEIGHT:-800}
poll_ms=${VNC_POLL_MS:-20}
reduced_motion=${REDUCED_MOTION:-0}
url=${START_URL:-https://valoridle.com.br/}
[[ $width =~ ^[0-9]{3,4}$ && $height =~ ^[0-9]{3,4}$ ]] || {
    echo 'Resolução inválida.' >&2; exit 1;
}
((10#$width >= 640 && 10#$width <= 3840 && 10#$height >= 480 && 10#$height <= 2160)) || {
    echo 'Resolução fora do intervalo 640x480 a 3840x2160.' >&2; exit 1;
}
[[ $poll_ms =~ ^[0-9]{1,4}$ ]] && ((10#$poll_ms >= 10 && 10#$poll_ms <= 1000)) || {
    echo 'VNC_POLL_MS deve estar entre 10 e 1000 milissegundos.' >&2; exit 1;
}
[[ $reduced_motion == 0 || $reduced_motion == 1 ]] || {
    echo 'REDUCED_MOTION deve ser 0 ou 1.' >&2; exit 1;
}
[[ $url == https://* || $url == http://* || $url == about:blank ]] || {
    echo 'START_URL deve ser HTTP(S) ou about:blank.' >&2; exit 1;
}
if [[ ${1:-} == --check-config ]]; then
    printf 'Resolução=%sx%s; VNC_POLL_MS=%s; REDUCED_MOTION=%s\n' "$width" "$height" "$poll_ms" "$reduced_motion"
    exit 0
fi
browser_options=()
((reduced_motion)) && browser_options+=(--force-prefers-reduced-motion)
vnc_options=(-wait "$poll_ms" -defer "$poll_ms")
# Preserve the normal input-adaptive polling behavior at its default cadence.
if ((10#$poll_ms != 20)); then
    vnc_options+=(-wait_ui 1 -setdefer 0)
fi
mkdir -p "$HOME" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
[[ -w /data/profile ]] || { echo 'Perfil sem permissão para UID 1000.' >&2; exit 1; }
# Each volume has exactly one writer. Chromium leaves these behind on abrupt stops.
rm -f /data/profile/SingletonLock /data/profile/SingletonSocket /data/profile/SingletonCookie

pids=()
cleanup() {
    trap - EXIT TERM INT
    # Do not tear down Xvfb or kill renderers before the browser flushes storage.
    python3 /opt/hub/close-browser.py || true
    for pid in "${pids[@]}"; do kill -TERM -- "-$pid" 2>/dev/null || true; done
    for ((i=0; i<100; i++)); do
        alive=0
        for pid in "${pids[@]}"; do
            if kill -0 -- "-$pid" 2>/dev/null; then alive=1; fi
        done
        ((alive)) || break
        sleep 0.2
    done
    for pid in "${pids[@]}"; do kill -KILL -- "-$pid" 2>/dev/null || true; done
    wait || true
}
trap cleanup EXIT
trap 'exit 0' TERM INT
launch() { setsid "$@" & pids+=("$!"); }

launch Xvfb "$DISPLAY" -screen 0 "${width}x${height}x24" -nolisten tcp
ready=0
for ((i=0; i<100; i++)); do
    if xdpyinfo -display "$DISPLAY" >/dev/null 2>&1; then ready=1; break; fi
    sleep 0.1
done
((ready)) || { echo 'Xvfb não iniciou.' >&2; exit 1; }
launch fluxbox -display "$DISPLAY"
# VNC stays on container loopback. Only websockify is reachable on the Docker network.
launch x11vnc -display "$DISPLAY" -localhost -rfbport 5900 -forever -shared -nopw -quiet \
    "${vnc_options[@]}"
launch websockify --web=/usr/share/novnc --heartbeat=30 6080 127.0.0.1:5900
# Container sandbox tradeoff documented in README; no host capabilities are granted.
launch dbus-run-session -- chromium \
    --no-sandbox --disable-dev-shm-usage --no-first-run --no-default-browser-check \
    --password-store=basic --user-data-dir=/data/profile \
    --disk-cache-dir=/tmp/chromium-cache "${browser_options[@]}" --start-maximized "$url"

# Any core component exiting tears down the session; Compose restarts the container.
set +e
wait -n "${pids[@]}"
status=$?
set -e
echo "Componente da sessão encerrou (status $status); reiniciando sessão." >&2
exit 1
