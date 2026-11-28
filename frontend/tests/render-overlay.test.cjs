const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

class Context2D {
  constructor(canvas) {
    this.canvas = canvas; this._alpha = 1; this.transform = [1, 0, 0, 1, 0, 0];
    this.draws = []; this.transforms = []; this.alphaWrites = []; this.stack = [];
    this.globalCompositeOperation = 'source-over'; this.filter = 'none';
    this.shadowBlur = this.shadowOffsetX = this.shadowOffsetY = 0;
  }
  get globalAlpha() { return this._alpha; }
  set globalAlpha(value) {
    this.alphaWrites.push(value);
    value = Number(value);
    if (Number.isFinite(value) && value >= 0 && value <= 1) this._alpha = value;
  }
  save() { this.stack.push({ alpha: this._alpha, transform: [...this.transform] }); }
  restore() { const state = this.stack.pop(); this._alpha = state.alpha; this.transform = state.transform; }
  setTransform(...values) { this.transform = values; this.transforms.push([...values]); }
  drawImage(image, ...args) {
    this.draws.push({ label: image.label, image, args, alpha: this._alpha, transform: [...this.transform] });
  }
  measureText(text) {
    return { width: text.length * 6, actualBoundingBoxLeft: 2, actualBoundingBoxRight: text.length * 6,
      actualBoundingBoxAscent: 8, actualBoundingBoxDescent: 3 };
  }
  fillText(text) { this.canvas.label = text; }
  strokeText() {}
  createLinearGradient() { return { addColorStop() {} }; }
}

function canvas(width = 1, height = 1) {
  const result = { width, height };
  result.context = new Context2D(result);
  result.getContext = () => result.context;
  return result;
}

function fixture({ zoom = 2, dpr = 1, width = 200, height = 100 } = {}) {
  const world = canvas().context, display = canvas(width, height).context;
  const namespace = { Renderer: { ctx: world, dctx: display, zoom, dpr } };
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/01_core_config_and_realms.js'), 'utf8');
  const start = source.indexOf('// Module #7:');
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  vm.runInNewContext(block.slice(block.indexOf('!function')), {
    __ns_: namespace, document: { createElement: () => canvas(), fonts: { addEventListener() {} } },
  });
  const pixel = namespace.Pixel;
  return { pixel, world, display, renderer: namespace.Renderer,
    image(label, x, y, w = 4, h = 4, alpha = 1) {
      pixel.mapImage(world, x, y, { label }, w, h, alpha);
    },
    text(text, x, y, align = 'left', alpha = 1) {
      world.globalAlpha = alpha;
      pixel.text(world, x, y, text, '#fff', '#000', undefined, align);
    },
    title(x, y) {
      world.globalAlpha = 1;
      pixel.nhan(world, x, y, { id: 'jade', ten: 'Jade', quang: '#fff', vienNgoai: '#222',
        vienChu: '#444', mauChu: ['#fff', '#eee', '#ddd'] });
    },
    flush() { pixel.flushTextOverlay(display, namespace.Renderer); },
  };
}

test('visible overlay keeps exact order, alignment, alpha and bitmap coordinates at high DPR', () => {
  const f = fixture({ zoom: 2, dpr: 1.5, width: 300, height: 180 });
  f.text('abcd', 30, 20, 'center', 0.75);
  f.image('icon', 10, 11, 7, 8, 0.75);
  f.title(60, 25);
  f.text('right', 90, 50, 'right', 0.6);
  f.flush();
  assert.deepEqual(f.display.draws.map((draw) => draw.label), ['abcd', 'icon', 'Jade', 'right']);
  const [text, icon, title, right] = f.display.draws;
  assert.deepEqual(text.args, [45, 33]);
  assert.deepEqual(icon.args, [10, 11, 7, 8]);
  assert.deepEqual(icon.transform, [3, 0, 0, 3, 0, 0]);
  assert.deepEqual(title.args, [Math.round(180 - title.image.width / 2), 31]);
  assert.deepEqual(right.args, [171, 123]);
  assert.deepEqual(f.display.draws.map((draw) => draw.alpha), [0.75, 0.75, 1, 0.6]);
  for (const draw of [text, title, right]) assert.deepEqual(draw.transform, [1, 0, 0, 1, 0, 0]);
  assert.equal(f.pixel.overlayQueue().length, 0);
});

test('exact bitmap bounds retain partially visible text and title padding while clipping offscreen entries', () => {
  const f = fixture();
  f.text('left edge', -5, 25);
  f.text('right edge', 100, 25, 'right');
  f.text('top edge', 20, 0);
  f.title(50, -1);
  f.text('far left', -100, 25);
  f.text('below', 20, 100);
  f.title(50, -100);
  f.image('touch right', 100, 10);
  f.image('touch left', -2, 10, 2, 2);
  f.image('partial right', 99.75, 10);
  f.image('partial left', -2, 10, 2.1, 2);
  f.image('touch bottom', 10, 50);
  f.image('partial bottom', 10, 49.75);
  f.flush();
  assert.deepEqual(f.display.draws.map((draw) => draw.label), [
    'left edge', 'right edge', 'top edge', 'Jade', 'partial right', 'partial left', 'partial bottom',
  ]);
  assert.ok(f.display.draws[3].args[1] < 0, 'title bitmap still overlaps the top despite its anchor being outside');
});

test('consecutive entries coalesce state writes and restore the callers canvas state', () => {
  const f = fixture();
  f.display._alpha = 0.3;
  f.display.transform = [4, 0, 0, 4, 7, 9];
  f.text('a', 10, 20, 'left', 0.5);
  f.text('b', 20, 20, 'left', 0.5);
  f.image('aura', 30, 20, 4, 4, 0.5);
  f.image('badge', 40, 20, 4, 4, 0.5);
  f.text('c', 50, 20, 'left', 0.5);
  f.flush();
  assert.equal(f.display.draws.length, 5);
  assert.deepEqual(f.display.transforms, [[1, 0, 0, 1, 0, 0], [2, 0, 0, 2, 0, 0], [1, 0, 0, 1, 0, 0]]);
  assert.deepEqual(f.display.alphaWrites, [0.5]);
  assert.equal(f.display.globalAlpha, 0.3);
  assert.deepEqual(f.display.transform, [4, 0, 0, 4, 7, 9]);
  assert.equal(f.display.stack.length, 0);
});

test('culled and transparent entries preserve Canvas invalid-alpha inheritance', () => {
  const f = fixture();
  f.image('offscreen', 1000, 1000, 4, 4, 0.25);
  f.image('nan inherits', 10, 10, 4, 4, NaN);
  f.image('negative inherits', 20, 10, 4, 4, -1);
  f.image('transparent', 30, 10, 4, 4, 0);
  f.image('transparent inheritance', 40, 10, 4, 4, NaN);
  f.image('opaque', 50, 10, 4, 4, 1);
  f.flush();
  assert.deepEqual(f.display.draws.map((draw) => [draw.label, draw.alpha]), [
    ['nan inherits', 0.25], ['negative inherits', 0.25], ['opaque', 1],
  ]);
});

test('outer shadows, filters and compositing modes keep the original draw path', () => {
  for (const settings of [{ shadowBlur: 8 }, { shadowOffsetX: 20 }, { shadowOffsetY: 20 },
    { filter: 'blur(8px)' }, { globalCompositeOperation: 'copy' }]) {
    const f = fixture();
    Object.assign(f.display, settings);
    f.image('outside', 1000, 1000);
    f.image('zero alpha', 20, 20, 4, 4, 0);
    f.flush();
    assert.deepEqual(f.display.draws.map((draw) => draw.label), ['outside', 'zero alpha']);
  }
});

test('resize and DPR changes recreate text sprites and lost-display flushes discard stale queues', () => {
  const f = fixture({ zoom: 1 });
  f.text('resize', 20, 20); f.flush();
  const first = f.display.draws[0].image;
  f.renderer.dpr = 2;
  f.text('resize', 20, 20); f.flush();
  const next = f.display.draws[1].image;
  assert.notEqual(next, first);
  assert.equal(first.width, 0, 'the old scale cache is released');
  assert.ok(next.width > 1);
  f.text('stale', 20, 20);
  f.pixel.flushTextOverlay(null, null);
  f.flush();
  assert.equal(f.display.draws.length, 2);
});
