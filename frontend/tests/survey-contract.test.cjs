const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');
const { TextEncoder } = require('node:util');

class Element {
  constructor(tag) {
    this.tagName = tag; this.children = []; this.listeners = {}; this.dataset = {}; this.disabled = false; this._classes = new Set(); this._text = '';
    this.classList = { add: (...names) => names.forEach(name => this._classes.add(name)), remove: (...names) => names.forEach(name => this._classes.delete(name)), toggle: (name, on) => on ? this._classes.add(name) : this._classes.delete(name) };
  }
  set className(value) { this._classes = new Set(value.split(/\s+/).filter(Boolean)); }
  get className() { return [...this._classes].join(' '); }
  set textContent(value) { this._text = String(value); this.children = []; }
  get textContent() { return this._text + this.children.map(child => child.textContent).join(''); }
  appendChild(child) { this.children.push(child); return child; }
  addEventListener(name, callback) { this.listeners[name] = callback; }
  setAttribute() {}
  click() { if (!this.disabled) this.listeners.click?.(); }
  input(value) { this.value = value; this.listeners.input?.(); }
}

function fixture(reply) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine/08_entities_network_and_gateway.js'), 'utf8');
  const start = source.indexOf('// Module #471:');
  assert.notEqual(start, -1);
  const block = source.slice(start, source.indexOf('\n} catch (err)', start));
  const sent = [], dialogs = [];
  const ns = {
    Gateway: { connected: true, ready: true, cmd(command, payload, callback) { sent.push({ command, payload }); callback(reply); } },
    HUD: { openDialog(title, text, options) {
      const element = new Element('dialog'); dialogs.push({ title, text, element }); options?.content?.(element);
    } },
  };
  vm.runInNewContext(block.slice(block.indexOf('!function')), { __ns_: ns, TextEncoder, document: { createElement: tag => new Element(tag) } });
  return { ui: ns.KhaoSatUI, sent, dialogs };
}

function elements(root) { return [root, ...root.children.flatMap(elements)]; }

test('configured survey success keeps the public payload and promises only administrative review', () => {
  const f = fixture({ ok: true, daLam: true, tt: 'cho' });
  f.ui.nhan({ id: 'local-test', tieuDe: 'Phiếu kiểm thử', cau: [{ id: 'choice', hoi: 'Chọn một', loai: 'mot', chon: ['Có', 'Không'] }] });
  f.ui.mo('local-test');
  const form = f.dialogs[0].element;
  elements(form).find(element => element.className.split(' ').includes('ks-chon')).click();
  elements(form).find(element => element.className.split(' ').includes('gopy-gui')).click();
  assert.deepEqual(JSON.parse(JSON.stringify(f.sent)), [{ command: 'khaosat.gui', payload: { id: 'local-test', tl: '{"choice":0}' } }]);
  assert.equal(f.ui.phieu('local-test').daLam, true);
  assert.equal(f.ui.phieu('local-test').tt, 'cho');
  assert.equal(f.dialogs.at(-1).text, 'Đã gửi phiếu. Ban quản trị sẽ xem xét câu trả lời. Đa tạ đạo hữu!');
  assert.doesNotMatch(f.dialogs.at(-1).text, /quà|vào túi/i);
});

test('survey approval status does not claim a reward was delivered', () => {
  const { ui } = fixture();
  assert.equal(ui.chuTrangThai({ daLam: true, tt: 'duyet' }), 'Đã duyệt');
  assert.equal(ui.chuTrangThai({ daLam: true, tt: 'cho' }), 'Đã gửi · Chờ ban quản trị duyệt');
  assert.equal(ui.chuTrangThai({ daLam: false }), '');
});

for (const [label, value, rawUnderLimit] of [
  ['Unicode UTF-8', '😀'.repeat(1000), false],
  ['nested JSON escaping with Unicode and control characters', '漢😀"\\\n\t\r'.repeat(180), true],
]) {
  test(`survey rejects oversized ${label} before Gateway and preserves editable draft`, () => {
    const f = fixture({ ok: true, daLam: true, tt: 'cho' });
    const questions = Array.from({ length: 9 }, (_, index) => ({ id: `text${index}`, hoi: `Câu ${index}`, loai: 'chu', toiDa: 2000 }));
    f.ui.nhan({ id: 'size-test', tieuDe: 'Kiểm tra dung lượng', cau: questions });
    f.ui.mo('size-test');
    const form = f.dialogs[0].element;
    const fields = elements(form).filter(element => element.tagName === 'textarea');
    fields.forEach(field => field.input(value));
    assert.ok(fields.every(field => field.value === value), 'input is within each configured UTF-16 limit');
    const answers = JSON.stringify(Object.fromEntries(questions.map(question => [question.id, value.trim()])));
    const envelope = JSON.stringify({ id: 'size-test', tl: answers, op: 'cmd', cmd: 'khaosat.gui', rid: Number.MAX_SAFE_INTEGER });
    assert.ok(answers.length < 32768, 'UTF-16 character count alone must not permit this command');
    assert.equal(Buffer.byteLength(answers, 'utf8') <= 32768, rawUnderLimit);
    assert.ok(Buffer.byteLength(envelope, 'utf8') > 32768, 'the complete UTF-8 wire message exceeds the transport limit');
    const button = elements(form).find(element => element.className.split(' ').includes('gopy-gui'));
    button.click();
    assert.equal(f.sent.length, 0, 'oversized command never reaches Gateway');
    assert.equal(button.disabled, false);
    assert.equal(button.textContent, 'Gửi phiếu');
    const error = elements(form).find(element => element.className.split(' ').includes('gopy-loi'));
    assert.match(error.textContent, /quá dài/);
    assert.equal(error.className.split(' ').includes('hidden'), false);
    assert.ok(fields.every(field => field.value === value), 'rejection never truncates answers');

    f.ui.mo('size-test');
    const reopened = f.dialogs.at(-1).element;
    const reopenedFields = elements(reopened).filter(element => element.tagName === 'textarea');
    assert.ok(reopenedFields.every(field => field.value === value), 'reopening retains the whole draft');
    reopenedFields.forEach(field => field.input('Đã rút ngắn 😀 "\\\n\t\r x'));
    elements(reopened).find(element => element.className.split(' ').includes('gopy-gui')).click();
    assert.equal(f.sent.length, 1, 'shortened draft can be submitted normally');
    const sentAnswers = JSON.parse(f.sent[0].payload.tl);
    questions.forEach(question => assert.equal(sentAnswers[question.id], 'Đã rút ngắn 😀 "\\\n\t\r x'));
    assert.equal(f.ui.phieu('size-test').daLam, true);
  });
}
