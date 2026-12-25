"""Local-only site for exercising real Chromium storage; never contacts the game."""
import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

reports = {}
PAGE = b'''<!doctype html><meta charset="utf-8"><title>Teste de perfil</title>
<h1>Teste local do hub</h1><script>
const slot = new URLSearchParams(location.search).get('slot');
let token = localStorage.getItem('hub-test');
if (!token) {
  token = Date.now() + '-' + Math.random();
  localStorage.setItem('hub-test', token);
}
let cookie = document.cookie.split('; ').find(value => value.startsWith('hub-test='));
if (!cookie) {
  document.cookie = 'hub-test=' + token + '; Max-Age=86400; SameSite=Strict; Path=/';
  cookie = 'hub-test=' + token;
}
fetch('/report?slot=' + slot + '&token=' + encodeURIComponent(token) +
      '&cookie=' + encodeURIComponent(cookie.slice('hub-test='.length)) +
      '&width=' + screen.width + '&height=' + screen.height +
      '&motion=' + matchMedia('(prefers-reduced-motion: reduce)').matches);
</script>'''


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        url = urlsplit(self.path)
        if url.path == '/reports':
            body = json.dumps(reports).encode()
            content_type = 'application/json'
        elif url.path == '/report':
            query = parse_qs(url.query)
            reports[query['slot'][0]] = {
                'token': query['token'][0], 'cookie': query['cookie'][0],
                'visits': reports.get(query['slot'][0], {}).get('visits', 0) + 1,
                'width': int(query['width'][0]), 'height': int(query['height'][0]),
                'reduced_motion': query['motion'][0] == 'true',
            }
            body, content_type = b'ok', 'text/plain'
        else:
            body, content_type = PAGE, 'text/html'
        self.send_response(200)
        self.send_header('Content-Type', content_type)
        self.send_header('Content-Length', str(len(body)))
        self.send_header('Cache-Control', 'no-store')
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_args):
        pass


ThreadingHTTPServer(('0.0.0.0', 8000), Handler).serve_forever()
