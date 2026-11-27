const assert = require('node:assert/strict');
const { createHash } = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const test = require('node:test');

function legacyModule(file, number) {
  const source = fs.readFileSync(path.join(__dirname, '../src/engine', file), 'utf8');
  const start = source.indexOf(`// Module #${number}:`);
  assert.notEqual(start, -1, `real legacy module #${number} must exist`);
  const end = source.indexOf('\n} catch (err)', start);
  assert.notEqual(end, -1, `real legacy module #${number} must be complete`);
  const module = source.slice(start, end);
  const iife = module.indexOf('!function');
  // The configuration module uses a comma expression before its IIFE.
  const body = module.slice(iife < 0 ? module.indexOf('__ns_ =') : iife);
  assert.ok(body.includes('}(__ns_'), `real legacy module #${number} must invoke its IIFE`);
  return body;
}

function pricingFixture() {
  const nodes = new Map();
  let document;

  // Keep child nodes and click listeners so assertions exercise the real public
  // rendering paths, including selecting a bag item and opening its details.
  class Element {
    constructor(tag) {
      this.tagName = tag.toUpperCase();
      this.children = [];
      this.className = '';
      this.text = '';
      this.attributes = {};
      this.dataset = {};
      this.listeners = {};
      this.style = { setProperty() {} };
      this.classList = {
        contains: (name) => this.className.split(/\s+/).includes(name),
        add: (...names) => { this.className = [...new Set(this.className.split(/\s+/).filter(Boolean).concat(names))].join(' '); },
        remove: (...names) => { this.className = this.className.split(/\s+/).filter((name) => !names.includes(name)).join(' '); },
        toggle: (name, force) => {
          const present = force === undefined ? !this.classList.contains(name) : !!force;
          this.classList[present ? 'add' : 'remove'](name);
          return present;
        },
      };
    }
    get textContent() { return this.text + this.children.map((child) => child.textContent).join(''); }
    set textContent(value) { this.text = String(value); this.children = []; }
    set innerHTML(value) { this.textContent = value; }
    get innerHTML() { return this.textContent; }
    get firstChild() { return this.children[0] || null; }
    get firstElementChild() { return this.firstChild; }
    get parentElement() { return this.parentNode; }
    appendChild(child) { this.children.push(child); child.parentNode = this; return child; }
    removeChild(child) { this.children.splice(this.children.indexOf(child), 1); child.parentNode = null; return child; }
    setAttribute(name, value) { this.attributes[name] = String(value); }
    getAttribute(name) { return this.attributes[name] ?? null; }
    addEventListener(name, listener) { (this.listeners[name] ||= []).push(listener); }
    click() { for (const listener of this.listeners.click || []) listener({ target: this }); }
    focus() { document.activeElement = this; }
    getContext() { return {}; }
    getBoundingClientRect() { return { left: 0, top: 0, width: 100, height: 100 }; }
    querySelectorAll(selector) {
      const result = [];
      const matches = (element) => selector.startsWith('.')
        ? selector.slice(1).split('.').every((name) => element.classList.contains(name))
        : selector.startsWith('[data-')
          ? Object.prototype.hasOwnProperty.call(element.dataset, selector.slice(6, -1))
          : element.tagName.toLowerCase() === selector;
      const walk = (element) => {
        for (const child of element.children) {
          if (matches(child)) result.push(child);
          walk(child);
        }
      };
      walk(this);
      return result;
    }
    querySelector(selector) { return this.querySelectorAll(selector)[0] || null; }
  }

  function node(id) {
    if (!nodes.has(id)) {
      const element = new Element('div');
      element.id = id;
      element.className = 'hidden';
      nodes.set(id, element);
    }
    return nodes.get(id);
  }
  document = {
    activeElement: null,
    createElement: (tag) => new Element(tag),
    getElementById: node,
    contains: () => true,
    addEventListener() {},
    body: new Element('body'),
  };
  const window = { addEventListener() {}, localStorage: { getItem: () => null } };
  const namespace = {
    Utils: { $: (selector) => node(selector.slice(1)), store: { get: (_key, fallback) => fallback } },
    Loot: { gradeKey: () => 'common', tierClass: () => '' },
    Player: { meleeDamage: () => 0 },
    Progress: { stones: 0, realmId: 'luyen_khi_5', gender: 'male', addStones() {} },
    Quest: { flags: {}, save() {} },
  };
  const context = vm.createContext({
    __ns_: namespace, window, document, console,
    setTimeout: () => 1, clearTimeout() {}, setInterval: () => 1, clearInterval() {},
  });
  function evaluate(file, number) { vm.runInContext(legacyModule(file, number), context); }
  evaluate('01_core_config_and_realms.js', 1);
  evaluate('02_items_skills_and_quests.js', 16);
  // Icon painting is unrelated to the text and action state being tested.
  namespace.drawItemIcon = () => {};
  const ids = ['linh_ngu', 'ca_song', 'ngung_than_boi', 'bi_tich_dan_linh', 'bach_y'];
  namespace.ITEMS = Object.fromEntries(ids.map((id) => {
    assert.ok(namespace.ITEMS[id], `real catalog item ${id} must exist`);
    return [id, namespace.ITEMS[id]];
  }));
  for (const id of ids) namespace.Inventory.add(id, 2);
  evaluate('07_cutscenes_and_dao_animations.js', 460);
  namespace.HUD.init();
  evaluate('09_hud_and_modal_controllers.js', 548);

  function selectBagItem(id) {
    namespace.HUD.bagFilter = namespace.ITEMS[id].slot ? 'trang-bi'
      : namespace.ITEMS[id].type === 'bi_tich' ? 'dao-thuat' : 'vat-pham';
    namespace.HUD.openBag('trang-bi');
    const selected = node('bag-list').children.find((element) => element.dataset.item === id);
    assert.ok(selected, `bag must render the real item ${id}`);
    selected.click();
    assert.equal(node('bag').classList.contains('hidden'), false);
    assert.equal(node('bag-detail').classList.contains('hidden'), false);
    return node('bag-detail');
  }
  function selectEquipmentSlot(slot) {
    namespace.HUD.openBag('trang-bi');
    const selected = node('equipment-slots').children.find((element) => element.classList.contains(`equip-${slot}`));
    assert.ok(selected, `equipment must render slot ${slot}`);
    selected.click();
    return node('bag-detail');
  }
  function encyclopediaPrice(id) {
    namespace.Encyclopedia.state.selectedId = `item:${id}`;
    assert.equal(namespace.Encyclopedia.open(), true);
    assert.equal(node('encyclopedia').classList.contains('hidden'), false);
    const stats = node('encyclopedia-detail').querySelector('.encyclopedia-stats');
    assert.ok(stats, 'visible encyclopedia details must contain the stats list');
    const label = stats.children.findIndex((element) => element.tagName === 'DT' && element.textContent === 'Giá bán NPC');
    assert.notEqual(label, -1, 'visible encyclopedia details must label the NPC sale price');
    assert.equal(stats.children[label + 1]?.tagName, 'DD');
    return stats.children[label + 1].textContent;
  }
  return { namespace, node, selectBagItem, selectEquipmentSlot, encyclopediaPrice };
}

test('selecting a sellable bag item visibly renders its real NPC unit price and sell action', () => {
  const fixture = pricingFixture();
  assert.equal(fixture.namespace.Inventory.salePrice('linh_ngu'), 4);
  const detail = fixture.selectBagItem('linh_ngu');
  assert.equal(detail.querySelector('.item-sale-price')?.textContent, 'Giá bán NPC: 4 Linh Thạch/món');
  assert.ok(detail.querySelectorAll('button').some((button) => button.textContent === 'Bán · 4 Linh Thạch'));
});

test('equipped details retain the real price without offering to sell the equipped item', () => {
  const fixture = pricingFixture();
  assert.equal(fixture.namespace.Inventory.equip('ngung_than_boi').ok, true);
  assert.equal(fixture.namespace.Inventory.salePrice('ngung_than_boi'), 12);
  const detail = fixture.selectEquipmentSlot('phap_boi');
  assert.equal(detail.querySelector('.item-sale-price')?.textContent, 'Giá bán NPC: 12 Linh Thạch/món');
  assert.ok(detail.textContent.includes('Đang trang bị'));
  assert.equal(detail.querySelectorAll('button').some((button) => button.textContent.startsWith('Bán ·')), false);
});

for (const [id, reason] of [['ca_song', 'zero-price material'], ['bi_tich_dan_linh', 'protected skill book'], ['bach_y', 'wardrobe outfit']]) {
  test(`selected ${reason} visibly explains that NPC selling is unavailable`, () => {
    const fixture = pricingFixture();
    assert.equal(fixture.namespace.Inventory.salePrice(id), 0);
    const detail = fixture.selectBagItem(id);
    assert.equal(detail.querySelector('.item-sale-price')?.textContent, 'Giá bán NPC: Không thể bán cho NPC');
    assert.equal(detail.querySelectorAll('button').some((button) => button.textContent.startsWith('Bán ·')), false);
  });
}

test('an empty equipment slot does not render an item sale price', () => {
  const fixture = pricingFixture();
  const detail = fixture.selectEquipmentSlot('giap');
  assert.ok(detail.textContent.includes('Ô trang bị đang trống'));
  assert.equal(detail.querySelector('.item-sale-price'), null);
  assert.equal(detail.textContent.includes('Giá bán NPC'), false);
});

for (const [id, expected] of [['linh_ngu', '4 Linh Thạch/món'], ['ca_song', 'Không thể bán cho NPC'], ['bi_tich_dan_linh', 'Không thể bán cho NPC'], ['bach_y', 'Không thể bán cho NPC']]) {
  test(`opening the encyclopedia visibly renders the shared NPC price for ${id}`, () => {
    const fixture = pricingFixture();
    assert.equal(fixture.encyclopediaPrice(id), expected);
    assert.equal(fixture.encyclopediaPrice(id), fixture.namespace.HUD.itemSalePriceLabel(fixture.namespace.ITEMS[id]));
  });
}

function pricingData() {
  return JSON.parse(fs.readFileSync(path.join(__dirname, '../../data/game_data.json'), 'utf8'));
}

test('all 578 catalog prices match the real offline inventory resale rules', () => {
  const data = pricingData();
  const namespace = {
    OPTIONS: data.OPTIONS,
    CONFIG: data.CONFIG,
    // JSON retains title definitions but cannot retain their ID helper. Seed it
    // before evaluating Inventory so its title-card no-sale overrides are built.
    DanhHieu: { ...data.DanhHieu, maVat: (id) => `danh_hieu_${id}` },
  };
  const context = vm.createContext({ __ns_: namespace, console });
  vm.runInContext(legacyModule('02_items_skills_and_quests.js', 16), context);
  namespace.ITEMS = data.ITEMS;
  const ids = Object.keys(data.ITEMS);
  assert.equal(ids.length, 578);
  for (const id of ids) {
    const price = data.ITEMS[id].sellPrice;
    assert.ok(Number.isSafeInteger(price) && price >= 0, `${id} must have a nonnegative safe integer sellPrice`);
    assert.equal(price, namespace.Inventory.salePrice(id), `${id} must match the real offline NPC resale price`);
  }
});

test('pricing provenance identifies the complete sorted catalog price map', () => {
  const data = pricingData();
  const source = JSON.parse(fs.readFileSync(path.join(__dirname, '../../data/item_pricing_source.json'), 'utf8'));
  const ids = Object.keys(data.ITEMS).sort();
  const prices = Object.fromEntries(ids.map((id) => [id, data.ITEMS[id].sellPrice]));
  const digest = createHash('sha256').update(JSON.stringify(prices)).digest('hex');
  assert.equal(source.itemCount, 578);
  assert.equal(source.itemCount, ids.length);
  assert.equal(source.sellableItems, ids.filter((id) => prices[id] > 0).length);
  assert.equal(source.notSellableItems, ids.filter((id) => prices[id] === 0).length);
  assert.equal(source.priceMapSha256, digest);
});
