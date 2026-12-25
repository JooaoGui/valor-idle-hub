const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { runInNewContext } = require('node:vm');

const script = readFileSync(join(__dirname, '../src/economy.js'), 'utf8');
function fixture({ hostname = 'valoridle.com.br', protocol = 'https:', framed = false, loading = false } = {}) {
  const styles = [];
  const events = [];
  const window = {};
  window.top = framed ? {} : window;
  const document = {
    readyState: loading ? 'loading' : 'complete',
    head: { appendChild: style => styles.push(style) },
    getElementById: id => styles.find(style => style.id === id),
    createElement: tag => { assert.equal(tag, 'style'); return {}; },
    addEventListener: (...args) => events.push(args),
  };
  const context = { window, document, location: { hostname, protocol } };
  return { styles, events, execute: () => runInNewContext(script, context) };
}
for (const options of [{ hostname: 'example.invalid' }, { protocol: 'http:' }, { framed: true }]) {
  const f = fixture(options);
  f.execute();
  assert.equal(f.styles.length, 0, 'Unrelated pages or frames must remain unchanged');
}
const f = fixture({ loading: true });
f.execute();
assert.equal(f.styles.length, 0);
assert.equal(f.events[0][0], 'DOMContentLoaded');
assert.equal(f.events[0][2].once, true);
f.events[0][1]();
assert.equal(f.styles.length, 1);
f.execute();
f.events[1][1]();
assert.equal(f.styles.length, 1, 'Style must not be duplicated');
assert.match(f.styles[0].textContent, /box-shadow:\s*none/);
assert.doesNotMatch(f.styles[0].textContent, /display:|visibility:|animation:|animation-play-state:|pointer-events:/);
console.log('PASS: presentation is limited to game origin/top frame and leaves controls/animations intact.');
