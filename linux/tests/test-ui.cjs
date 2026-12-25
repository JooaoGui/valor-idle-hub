'use strict';
// Exercise the actual UI script with a small DOM adapter; no external packages.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
class Element {
  constructor(tagName = 'BUTTON') {
    this.tagName = tagName;
    this.dataset = {};
    this.attributes = {};
    this.listeners = {};
    this.hidden = false;
  }
  setAttribute(key, value) { this.attributes[key] = value; }
  addEventListener(type, callback) { this.listeners[type] = callback; }
}
const grid = new Element('MAIN');
const panels = [];
grid.append = panel => panels.push(panel);
const buttons = [1, 2, 4].map(layout => {
  const button = new Element(); button.dataset.layout = String(layout); return button;
});
const template = { content: { firstElementChild: { cloneNode() {
  const panel = new Element('SECTION');
  const children = Object.fromEntries(['h2', 'iframe', '.open', '.focus', '.reconnect']
    .map(selector => [selector, new Element()]));
  panel.querySelector = selector => children[selector];
  return panel;
} } } };
const listeners = {};
const document = {
  baseURI: 'http://127.0.0.1:9876/',
  querySelector: selector => selector === '#panels' ? grid : template,
  querySelectorAll: selector => selector === '[data-layout]' ? [grid, ...buttons] : buttons,
  addEventListener: (event, callback) => { listeners[event] = callback; },
};
vm.runInNewContext(fs.readFileSync(path.join(__dirname, '../web/app.js'), 'utf8'),
  { document, URL, URLSearchParams });
assert.equal(panels.length, 4);
panels.forEach((panel, index) => {
  const url = new URL(panel.querySelector('iframe').src);
  assert.equal(url.pathname, `/session/${index + 1}/vnc.html`);
  assert.equal(new URL(url.searchParams.get('path'), url).pathname, `/session/${index + 1}/websockify`);
  assert.equal(panel.hidden, false);
});
buttons[0].listeners.click();
assert.deepEqual(panels.map(panel => panel.hidden), [false, true, true, true]);
buttons[1].listeners.click();
assert.deepEqual(panels.map(panel => panel.hidden), [false, false, true, true]);
panels[1].querySelector('.focus').listeners.click();
assert.deepEqual(panels.map(panel => panel.hidden), [true, false, true, true]);
assert.equal(panels[1].querySelector('.focus').attributes['aria-pressed'], 'true');
listeners.keydown({ key: 'Escape' });
assert.deepEqual(panels.map(panel => panel.hidden), [false, false, true, true]);
buttons[2].listeners.click();
assert.deepEqual(panels.map(panel => panel.hidden), [false, false, false, false]);
const frame = panels[0].querySelector('iframe');
const original = frame.src;
frame.src = 'about:blank';
panels[0].querySelector('.reconnect').listeners.click();
assert.equal(frame.src, original);
console.log('PASS: interface 1/2/4, foco/Esc, reconexão e rotas relativas por sessão.');
