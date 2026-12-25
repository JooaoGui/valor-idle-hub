import ctypes
import argparse
from ctypes import wintypes
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from threading import Thread
import time
from urllib.parse import parse_qs, urlsplit

project = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description='Hidden local WebView2 fixture with disposable profiles.')
parser.add_argument('--economico', action='store_true')
economical = parser.parse_args().economico
(project / "target").mkdir(exist_ok=True)
scratch = Path(tempfile.mkdtemp(prefix="webview-route-", dir=project / "target"))
reports = {}


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        url = urlsplit(self.path)
        slot = parse_qs(url.query).get("slot", [""])[0]
        route = self.server.route
        if url.path == "/report" and slot:
            query = parse_qs(url.query)
            reports[slot] = (route, query["storage"][0], self.headers.get("Cookie"), query.get("motion", [""])[0])
            self.send_response(204)
            self.end_headers()
        elif url.path == "/" and slot:
            self.send_response(200)
            self.send_header("Content-Type", "text/html")
            self.end_headers()
            self.wfile.write(b"""<!doctype html><meta charset="utf-8">
                <button id="acctChip">Teste</button><main id="panel"></main>
                <script>
                const slot = new URLSearchParams(location.search).get('slot');
                if (!localStorage.key) localStorage.key = crypto.randomUUID();
                if (!document.cookie) document.cookie = 'session=' + localStorage.key + '; Max-Age=3600';
                const query = new URLSearchParams({slot, storage: localStorage.key,
                    motion: matchMedia('(prefers-reduced-motion: reduce)').matches});
                setInterval(() => fetch('/report?' + query, {cache: 'no-store'}), 300);
                if (slot !== '4') {
                    const cards = ['branco', 'azul', 'dourado', 'vermelho'].map((type, index) =>
                        `<div class="chest-card"><span class="bxc-n">x${index === 0 ? Number(slot) : 0}</span>` +
                        `<button data-act="openChest" data-k="${type}">Abrir</button></div>`).join('');
                    document.querySelector('#panel').innerHTML =
                        `<section class="sec bx2"><div class="chest-grid">${cards}</div></section>`;
                }
            </script>""")
        else:
            self.send_error(404)

    def log_message(self, *_):
        pass

    def do_CONNECT(self):
        try:
            self.send_response(502)
            self.end_headers()
        except ConnectionAbortedError:
            pass


def wait_for(predicate, message):
    for _ in range(100):
        if predicate():
            return
        time.sleep(.15)
    raise RuntimeError(f"{message}: {reports}")


with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as direct, \
        ThreadingHTTPServer(("127.0.0.1", 0), Handler) as proxy:
    for server, route in [(direct, "direta"), (proxy, "proxy")]:
        server.route = route
        Thread(target=server.serve_forever, daemon=True).start()
    shutil.copytree(project / "src", scratch / "src")
    shutil.copytree(project / "assets", scratch / "assets")
    for file in ("Cargo.toml", "Cargo.lock"):
        shutil.copyfile(project / file, scratch / file)
    manifest = scratch / "Cargo.toml"
    binary = scratch.name
    manifest.write_text(manifest.read_text().replace('name = "valor-idle-hub"', f'name = "{binary}"'))
    main = scratch / "src/main.rs"
    main.write_text(main.read_text(encoding="utf-8").replace(
        "SW_SHOWMAXIMIZED", "SW_HIDE").replace(
        "MessageBoxW(Some(window), &message, w!(\"Valor Idle Hub\"), MB_ICONERROR);",
                  'std::fs::write(std::env::var_os("VALOR_HUB_SMOKE_DATA").unwrap().to_string_lossy().to_string() + "/error.txt", message.to_string()).unwrap();'
        ), encoding="utf-8")
    webview = scratch / "src/webview.rs"
    webview.write_text(webview.read_text(encoding="utf-8").replace(
        'pub struct Panel(\n    ICoreWebView2Controller,\n    Rc<chests::Reading>,\n    Rc<status::Raw>,\n);',
        'pub struct Panel(ICoreWebView2Controller, Rc<chests::Reading>, Rc<status::Raw>, usize);'
    ).replace('Ok(Self(controller, Rc::default(), Rc::default()))', 'Ok(Self(controller, Rc::default(), Rc::default(), account))').replace(
        'https://valoridle.com.br/', f'http://127.0.0.1:{direct.server_port}/'
    ).replace(
        'Navigate(&HSTRING::from(GAME_URL)) }',
        'Navigate(&HSTRING::from(format!("{GAME_URL}?slot={}", self.3))) }'
    ).replace('var_os("LOCALAPPDATA")', 'var_os("VALOR_HUB_SMOKE_DATA")'
    ).replace('--proxy-server={proxy}', '--proxy-server={proxy} --proxy-bypass-list=<-loopback>'), encoding="utf-8")
    chests = scratch / "src/chests.js"
    chests.write_text(chests.read_text(encoding="utf-8").replace(
        "https://valoridle.com.br", f"http://127.0.0.1:{direct.server_port}"), encoding="utf-8")
    economy = scratch / "src/economy.rs"
    economy.write_text(economy.read_text(encoding="utf-8").replace(
        '--proxy-server={proxy}', '--proxy-server={proxy} --proxy-bypass-list=<-loopback>'), encoding="utf-8")
    ui = scratch / "src/ui.rs"
    ui.write_text(ui.read_text(encoding="utf-8").replace(
        'match action {\n            RELOAD', 'match action {\n            6 => self.change_route(index, None)?,\n            RELOAD'
    ).replace('w!("EDIT"),\n            "",\n            0,', f'w!("EDIT"),\n            "127.0.0.1:{proxy.server_port}",\n            0,'), encoding="utf-8")
    env = os.environ.copy()
    env["VALOR_HUB_SMOKE_DATA"] = str(scratch / "data")
    cargo_bin = Path(env["USERPROFILE"]) / ".cargo/bin"
    env["PATH"] = os.pathsep.join([str(Path(env["TEMP"]) / "valor-hub-gnu-bin"), str(cargo_bin), env["PATH"]])
    sysroot = Path(subprocess.check_output([str(cargo_bin / "rustc.exe"), "+stable-x86_64-pc-windows-gnu",
                                             "--print", "sysroot"], env=env, text=True).strip())
    env["CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER"] = str(
        sysroot / "lib/rustlib/x86_64-pc-windows-gnu/bin/rust-lld.exe")
    env["CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS"] = "-C linker-flavor=ld.lld"
    out = project / "target/x86_64-pc-windows-gnu/release"
    subprocess.run([str(cargo_bin / "cargo.exe"), "+stable-x86_64-pc-windows-gnu", "build",
                    "--offline", "--release", "--target", "x86_64-pc-windows-gnu",
                    "--target-dir", str(project / "target"), "--manifest-path", str(manifest)],
                   env=env, check=True)
    loader = project / "target/visual/x86_64-pc-windows-gnu/release/WebView2Loader.dll"
    if loader.is_file():
        shutil.copyfile(loader, out / loader.name)
    elif not (out / loader.name).is_file():
        raise RuntimeError(f"Coloque a DLL x64 do WebView2 em {loader} antes do teste.")
    user32 = ctypes.windll.user32
    callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    user32.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)
    user32.GetDlgItem.argtypes = (wintypes.HWND, ctypes.c_int)
    user32.GetDlgItem.restype = wintypes.HWND
    user32.SendMessageW.argtypes = (wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)
    arguments = [str(out / f"{binary}.exe")] + (["--economico"] if economical else [])
    with subprocess.Popen(arguments, env=env) as app:
        windows = []

        @callback_type
        def find_window(window, _):
            pid = wintypes.DWORD()
            user32.GetWindowThreadProcessId(window, ctypes.byref(pid))
            if pid.value == app.pid:
                title = ctypes.create_unicode_buffer(128)
                user32.GetWindowTextW(window, title, len(title))
                if title.value.startswith("Valor Idle Hub"):
                    windows.append(window)
            return True

        try:
            wait_for(lambda: len(reports) == 4, "Quatro sessões diretas não carregaram")
            before = reports.copy()
            installed = Path(os.environ['LOCALAPPDATA']) / 'Microsoft/Edge/User Data/Default/Extensions/bofnbamnleojaceeaboggidnideieeio'
            if installed.is_dir():
                copies = [path.parent for path in (scratch / 'data').rglob('otimizador/*/manifest.json')]
                assert len(copies) == 1 and not (copies[0] / '_metadata').exists(), copies
                print('PASSOU: extensao do Edge encontrada e copiada, versao', copies[0].name)
            if economical:
                assert all(value[3] == 'true' for value in before.values()), before
                print('PASSOU: preferência de movimento reduzido ativa nos quatro WebView2 da fixture.')
            user32.EnumWindows(find_window, 0)
            assert len(windows) == 1
            summary = user32.GetDlgItem(windows[0], 18)
            assert summary

            def summary_text():
                text = ctypes.create_unicode_buffer(100)
                user32.SendMessageW(summary, 0x000D, len(text), ctypes.addressof(text))
                return text.value

            wait_for(lambda: summary_text() == "Baús: 6 parcial (3/4)", "Resumo parcial incorreto")
            print("PASSOU: resumo nativo com dados das três abas Baús (3/4).")
            assert user32.PostMessageW(windows[0], 0x0111, 105, 0)
            wait_for(lambda: reports["1"][0] == "proxy", "Conta 1 não passou pelo proxy")
            assert reports["1"][1:] == before["1"][1:]
            assert all(reports[slot] == before[slot] for slot in ("2", "3", "4"))
            assert user32.PostMessageW(windows[0], 0x0111, 106, 0)
            wait_for(lambda: reports["1"][0] == "direta", "Conta 1 não voltou ao IP local")
            assert reports == before
            print("PASSOU: direta -> proxy -> direta somente na conta 1; cookies e localStorage preservados.")
        finally:
            if windows:
                user32.PostMessageW(windows[0], 0x0010, 0, 0)
            try:
                app.wait(timeout=12)
            except subprocess.TimeoutExpired:
                app.terminate()
            error = scratch / "data/error.txt"
            if error.exists():
                print(error.read_text(encoding="utf-8"))
            direct.shutdown()
            proxy.shutdown()
