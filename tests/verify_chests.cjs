const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const { runInNewContext } = require('node:vm');

const script = readFileSync(join(__dirname, '../src/chests.js'), 'utf8');
const visible = { checkVisibility: () => true };
const text = (innerText) => ({ ...visible, innerText });
function run({
    values = ['x0', 'x3', 'x5', 'x0'],
    divine = 'x2',
    dungeon = ['x4', 'x6'],
    signedIn = true,
    inventory = true,
    origin = 'https://valoridle.com.br',
    duplicate = false,
} = {}) {
    const types = ['branco', 'azul', 'dourado', 'vermelho'];
    const card = (value) => ({ querySelector: () => text(value) });
    const grid = {
        querySelectorAll(selector) {
            if (selector === '.chest-card.dv-cc') return divine === null ? [] : [card(divine)];
            const index = types.findIndex((type) => selector.includes(`"${type}"`));
            const match = { closest: () => card(values[index]) };
            return duplicate && index === 0 ? [match, match] : [match];
        },
    };
    const document = {
        querySelector(selector) {
            if (selector === '#acctChip') return signedIn ? visible : null;
            if (selector === '#panel > .sec.bx2') {
                return inventory ? { ...visible, querySelector: () => grid } : null;
            }
            throw new Error(`Seletor inesperado: ${selector}`);
        },
        querySelectorAll(selector) {
            assert.equal(selector, '#panel > .sec > .dchests > .dchest');
            return dungeon.map((value) => ({ querySelector: () => text(value) }));
        },
    };
    return runInNewContext(script, { document, location: { origin } });
}

assert.equal(run(), '0,3,5,0,2,10');
assert.equal(run({ values: ['x0', 'x0', 'x0', 'x0'], divine: null, dungeon: [] }), '0,0,0,0,0,0');
assert.equal(run({ values: ['x1,2K', 'x0', 'x0', 'x0'] }), null);
assert.equal(run({ origin: 'https://example.com' }), null);
assert.equal(run({ signedIn: false }), null);
assert.equal(run({ inventory: false }), null);
assert.equal(run({ duplicate: true }), null);
console.log('PASSOU: leitura exata, zeros, masmorras, origem, login, aba visível, abreviações e duplicatas.');
