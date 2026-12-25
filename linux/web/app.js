'use strict';

const grid = document.querySelector('#panels');
const template = document.querySelector('#panel-template');
const panels = [];
let layout = 4;
let focused = null;

function render() {
  grid.dataset.layout = focused === null ? String(layout) : '1';
  panels.forEach((panel, index) => {
    panel.hidden = focused === null ? index >= layout : focused !== index;
    const button = panel.querySelector('.focus');
    button.setAttribute('aria-pressed', String(focused === index));
    button.textContent = focused === index ? 'Voltar à grade' : 'Foco';
  });
  document.querySelectorAll('[data-layout]').forEach(button => {
    if (button.tagName === 'BUTTON') {
      button.setAttribute('aria-pressed', String(Number(button.dataset.layout) === layout));
    }
  });
}

for (let index = 0; index < 4; index++) {
  const panel = template.content.firstElementChild.cloneNode(true);
  const name = `Conta ${index + 1}`;
  const url = new URL(`session/${index + 1}/vnc.html`, document.baseURI);
  url.search = new URLSearchParams({
    autoconnect: '1', reconnect: '1', reconnect_delay: '2000',
    resize: 'scale', shared: '1', path: 'websockify',
  }).toString();
  panel.querySelector('h2').textContent = name;
  const frame = panel.querySelector('iframe');
  frame.title = `${name}: navegador remoto`;
  frame.src = url.href;
  panel.querySelector('.open').href = url.href;
  panel.querySelector('.focus').addEventListener('click', () => {
    focused = focused === index ? null : index;
    render();
  });
  panel.querySelector('.reconnect').addEventListener('click', () => { frame.src = url.href; });
  panels.push(panel);
  grid.append(panel);
}

document.querySelectorAll('button[data-layout]').forEach(button => {
  button.addEventListener('click', () => {
    layout = Number(button.dataset.layout);
    focused = null;
    render();
  });
});
document.addEventListener('keydown', event => {
  if (event.key === 'Escape') { focused = null; render(); }
});
render();
