import ctypes
from ctypes import wintypes
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from threading import Thread
import time
from urllib.parse import parse_qs, urlsplit

project = Path(__file__).resolve().parents[1]
(project / "target").mkdir(exist_ok=True)
scratch = Path(tempfile.mkdtemp(prefix="webview-visible-", dir=project / "target"))
reports = {}


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        url = urlsplit(self.path)
        slot = parse_qs(url.query).get("slot", [""])[0]
        route = self.server.route
        if url.path == "/report" and slot:
            query = parse_qs(url.query)
            reports[slot] = (route, query["storage"][0], self.headers.get("Cookie"), int(query["raf"][0]), int(query["tick"][0]), query["doc"][0], query["eco"][0], query["vo"][0], query.get("card", [""])[0])
            self.send_response(204)
            self.end_headers()
        elif url.path == "/" and slot:
            self.send_response(200)
            self.send_header("Content-Type", "text/html")
            self.end_headers()
            self.wfile.write(b"""<!doctype html><meta charset="utf-8">
                <button id="acctChip">Teste</button><main id="panel"></main>
                <section id="laneWrap"><div id="ecoBox"><ul class="eco-l"><li>x</li></ul></div></section>
                <button id="hudEco" onclick="document.body.classList.toggle('eco', this.classList.toggle('on'))">Economia</button>
                <script>
                const slot = new URLSearchParams(location.search).get('slot');
                if (!localStorage.key) localStorage.key = crypto.randomUUID();
                if (!document.cookie) document.cookie = 'session=' + localStorage.key + '; Max-Age=3600';
                const query = new URLSearchParams({slot, storage: localStorage.key,
                    motion: matchMedia('(prefers-reduced-motion: reduce)').matches});
                let raf = 0, tick = 0;
                const doc = crypto.randomUUID();
                function frame() { raf++; requestAnimationFrame(frame); }
                requestAnimationFrame(frame);
                setInterval(() => {
                    query.set('raf', raf); query.set('tick', ++tick); query.set('doc', doc);
                    const card = document.querySelector('#valor-hub-economia');
                    const art = card?.querySelector('img');
                    query.set('card', card ? [card.offsetHeight > 0, art.naturalWidth,
                        document.querySelector('.eco-l').offsetHeight > 0, card.querySelector('.vh-n').innerText.replace(/\\s+/g, ' ')].join('|') : '');
                    query.set('vo', !!document.querySelector('#vo-otimizador iframe') && document.querySelector('#vo-otimizador').style.display !== 'none');
                    query.set('eco', document.querySelector('#hudEco').classList.contains('on'));
                    fetch('/report?' + query, {cache: 'no-store'});
                }, 300);
                localStorage.setItem('valor-idle-save-v1:teste', JSON.stringify({
                    heroes: [{}, {}], items: Array(180).fill({}), invCap: 250, heroCap: 200, gold: 1234567,
                    prog: {cur: 412, max: 599}, stats: {xpRate: 209, goldRate: 25}, savedAt: Date.now(),
                    vipEnd: Date.now() + 29.5 * 864e5, chests: {branco: 3, azul: 2, dourado: 1, vermelho: 0},
                    dchests: [{}], set: {eco: false}}));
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


def wait_for(predicate, message):
    for _ in range(100):
        if predicate():
            return
        time.sleep(.15)
    raise RuntimeError(f"{message}: {reports}")


with ThreadingHTTPServer(("127.0.0.1", 0), Handler) as direct:
    direct.route = "direta"
    Thread(target=direct.serve_forever, daemon=True).start()
    shutil.copytree(project / "src", scratch / "src")
    shutil.copytree(project / "assets", scratch / "assets")
    for file in ("Cargo.toml", "Cargo.lock", "build.rs"):
        shutil.copyfile(project / file, scratch / file)
    manifest = scratch / "Cargo.toml"
    binary = scratch.name
    manifest.write_text(manifest.read_text().replace('name = "valor-idle-hub"', f'name = "{binary}"'))
    main = scratch / "src/main.rs"
    main.write_text(main.read_text(encoding="utf-8").replace(
        "SW_SHOWMAXIMIZED", "SW_SHOWNOACTIVATE").replace(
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
    env = os.environ.copy()
    env["VALOR_HUB_SMOKE_DATA"] = str(scratch / "data")
    cargo_bin = Path(env["USERPROFILE"]) / ".cargo/bin"
    env["PATH"] = os.pathsep.join([str(Path(env["TEMP"]) / "valor-hub-gnu-bin"), str(cargo_bin), env["PATH"]])
    sysroot = Path(subprocess.check_output([str(cargo_bin / "rustc.exe"), "+stable-x86_64-pc-windows-gnu",
                                             "--print", "sysroot"], env=env, text=True).strip())
    env["CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER"] = str(
        sysroot / "lib/rustlib/x86_64-pc-windows-gnu/bin/rust-lld.exe")
    env["CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS"] = "-C linker-flavor=ld.lld"
    ndk = Path('D:/projetos-joao/ferramentas/android-sdk/ndk/28.2.13676358/toolchains/llvm/prebuilt/windows-x86_64/bin')
    env['WINDRES'] = str(ndk / 'llvm-windres.exe')
    env['AR'] = str(ndk / 'llvm-ar.exe')
    out = project / "target/contas-visiveis-candidate/x86_64-pc-windows-gnu/release"
    subprocess.run([str(cargo_bin / "cargo.exe"), "+stable-x86_64-pc-windows-gnu", "build",
                    "--offline", "--release", "--target", "x86_64-pc-windows-gnu",
                    "--target-dir", str(project / "target/contas-visiveis-candidate"), "--manifest-path", str(manifest)],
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
    data = scratch / 'data/ValorIdleHub'
    data.mkdir(parents=True)
    prefs = data / 'preferencias.txt'
    prefs.write_text('2\n2\n100\t0\tOriginal 1\n100\t1\tOriginal 2\n100\t0\tOriginal 3\n100\t1\tOriginal 4\nactive=1,4,2,3\n')
    extension = Path(os.environ['LOCALAPPDATA']) / 'Microsoft/Edge/User Data/Default/Extensions/bofnbamnleojaceeaboggidnideieeio'
    has_extension = extension.is_dir()
    if has_extension:
        newest = max(extension.iterdir(), key=lambda p: [int(n) for n in p.name.split('_')[0].split('.')])
        local = data / 'otimizador/999.0.0'
        shutil.copytree(newest, local, ignore=shutil.ignore_patterns('_metadata'))
        patched = json.loads((local / 'manifest.json').read_text(encoding='utf-8'))
        patched['content_scripts'][0]['matches'] = ['http://127.0.0.1/*']
        (local / 'manifest.json').write_text(json.dumps(patched), encoding='utf-8')
    # Imagem do usuario no tamanho maximo aceito (4 MB); o PNG tolera bytes extras no fim.
    picture = data / 'economia.img'
    image = (project / 'assets/valor-idle-hub.png').read_bytes()
    picture.write_bytes(image + bytes(4 * 1024 * 1024 - len(image)))
    own = data / 'economia-2.img'
    shutil.copyfile(project / 'assets/economia.gif', own)
    width = lambda i: 40 if i == 2 else 736
    args = [str(out / f'{binary}.exe')]
    with subprocess.Popen(args, env=env) as app:
        windows = []
        @callback_type
        def find_window(window, _):
            pid = wintypes.DWORD()
            user32.GetWindowThreadProcessId(window, ctypes.byref(pid))
            title = ctypes.create_unicode_buffer(128)
            user32.GetWindowTextW(window, title, 128)
            if pid.value == app.pid and title.value.startswith('Valor Idle Hub'):
                windows.append(window)
            return True
        try:
            wait_for(lambda: len(reports) == 4, 'Quatro paginas nao carregaram')
            user32.EnumWindows(find_window, 0)
            assert len(windows) == 1, windows
            window = windows[0]
            def command(id):
                assert user32.PostMessageW(window, 0x0111, id, 0)
                time.sleep(.5)
            def rate():
                before = reports.copy()
                start = time.monotonic()
                time.sleep(3)
                seconds = time.monotonic() - start
                return {k: round((v[3]-before[k][3]) / seconds) for k, v in reports.copy().items()}
            def economy():
                time.sleep(1)
                return [reports[str(i)][6] for i in range(1, 5)]
            def progress(label):
                before = reports.copy()
                time.sleep(2)
                after = reports.copy()
                print(label, {k: (v[3]-before[k][3], v[4]-before[k][4], v[5] == before[k][5]) for k,v in after.items()}, flush=True)
                assert all(v[5] == before[k][5] and v[4] > before[k][4] for k,v in after.items())
                assert all(v[3] > before[k][3] for k,v in after.items()), 'RAF interrompido'
            assert {p.name for p in data.glob('conta-*')} == {'conta-1', 'conta-2', 'conta-3', 'conta-4'}
            user32.IsWindowVisible.argtypes = (wintypes.HWND,)
            def visible(index):
                return bool(user32.IsWindowVisible(user32.GetDlgItem(window, 100 + 10 * index)))
            def shows(expected):
                # Em PC ocupado a troca pode levar mais que a pausa do comando.
                start = time.monotonic()
                wait_for(lambda: [visible(index) for index in range(4)] == expected, f'Visiveis diferente de {expected}')
                if time.monotonic() - start > .1: print(f'troca levou +{time.monotonic() - start:.2f}s', flush=True)
            shows([True, False, False, True])
            assert user32.GetDlgItem(window, 19)
            progress('selecao 1/4')
            command(21)
            shows([True, True, False, True])
            progress('selecao 1/4/2')
            command(21)
            command(133)
            shows([False, False, False, True])
            progress('foco 4')
            command(133)
            progress('sair foco')
            shows([True, False, False, True])
            command(11)
            assert prefs.read_text().splitlines()[-3:] == ['active=1,4,2', 'fps=30', 'tela=1']
            command(10)
            assert prefs.read_text().splitlines()[-3:] == ['active=1,4', 'fps=30', 'tela=1']
            command(16)
            assert all(line.split('\t')[1] == '1' for line in prefs.read_text().splitlines()[2:6])
            command(16)
            assert all(line.split('\t')[1] == '0' for line in prefs.read_text().splitlines()[2:6])
            progress('quantidade e som')
            def text(id):
                buffer = ctypes.create_unicode_buffer(600)
                user32.SendMessageW(user32.GetDlgItem(window, id), 0x000D, 600, ctypes.addressof(buffer))
                return buffer.value
            wait_for(lambda: '(2/2)' in text(18), 'Baus nao lidos do save')
            print('Baus sem abrir a aba:', text(18), flush=True)
            children = []
            @callback_type
            def collect(child, _):
                buffer = ctypes.create_unicode_buffer(600)
                user32.SendMessageW(child, 0x000D, 600, ctypes.addressof(buffer))
                children.append(buffer.value)
                return True
            user32.EnumChildWindows(window, collect, 0)
            lines = [value for value in children if 'EXP/min' in value]
            print('Status:', lines, flush=True)
            assert lines == ['Pesadelo 2-3 · 12,5K EXP/min · 1,2M ouro · itens 180/250'] * 4
            if has_extension:
                command(33)
                wait_for(lambda: reports['1'][7] == 'true', 'Otimizador nao abriu')
                assert [reports[str(i)][7] for i in (2, 3, 4)] == ['false'] * 3
                command(33)
                wait_for(lambda: reports['1'][7] == 'false', 'Otimizador nao fechou')
                command(103)
                print('PASSOU: extensao real carregada; abre e fecha so na conta escolhida.', flush=True)
            else:
                print('PULADO: extensao nao instalada no Edge.', flush=True)
            card = lambda i: reports[str(i)][8]
            numbers = 'EXP/min 12,5K Ouro 1,2M Ouro/hora 90K Fase Pesadelo 2-3 Recorde Pesadelo 20-10 Itens 180/250 Heróis 2/200 Baús 7 VIP 29 dias'.replace('90K', '90,0K')
            wait_for(lambda: all(card(i).startswith(f'false|{width(i)}|true|') for i in range(1, 5)), 'Cartao nao montado')
            command(29)
            wait_for(lambda: all(card(i) == f'true|{width(i)}|false|' + numbers for i in range(1, 5)), 'Tela da economia incorreta')
            command(36)
            wait_for(lambda: all(card(i) == '' for i in range(1, 5)), 'Tela original nao voltou')
            command(36)
            wait_for(lambda: all(card(i).startswith(f'true|{width(i)}|') for i in range(1, 5)), 'Tela personalizada nao voltou')
            command(35)
            wait_for(lambda: all(card(i).startswith('true|40|') for i in range(1, 5)), 'Imagem padrao nao voltou')
            assert not picture.exists() and not own.exists()
            command(31)
            wait_for(lambda: all(card(i).startswith('false|') for i in range(1, 5)), 'Cartao continua fora da economia')
            print('PASSOU: tela da economia com numeros e imagem; alterna e volta ao padrao.', flush=True)
            limited = rate()
            print('FPS com limite 30:', limited, flush=True)
            assert all(20 <= fps <= 36 for fps in limited.values()), limited
            command(30)
            assert economy() == ['false', 'true', 'true', 'false']
            command(29)
            assert economy() == ['true'] * 4
            command(29)
            assert economy() == ['true'] * 4, 'ligar duas vezes nao pode desligar'
            command(31)
            assert economy() == ['false'] * 4
            documents = {k: (v[1], v[5]) for k, v in reports.items()}
            command(27)
            wait_for(lambda: all(reports[k][5] != documents[k][1] for k in documents), 'Paineis nao reabriram')
            time.sleep(2)
            assert all(reports[k][1] == documents[k][0] for k in documents), 'Perfil perdido'
            faster = rate()
            print('FPS com limite 60:', faster, flush=True)
            assert all(45 <= fps <= 70 for fps in faster.values()), faster
            assert prefs.read_text().splitlines()[-2:] == ['fps=60', 'tela=1']
            print('PASSOU: quatro documentos mantidos, timers/RAF progridem, selecao persistida.', flush=True)
        finally:
            if windows: user32.PostMessageW(windows[0], 0x0010, 0, 0)
            try: app.wait(timeout=12)
            except subprocess.TimeoutExpired: app.terminate()
    direct.shutdown()
