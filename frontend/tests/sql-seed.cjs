const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const sql = fs.readFileSync(path.join(__dirname, '../../database.sql'), 'utf8');
module.exports = function sqlSeed(key) {
  const parts = sql.split(`$pixel_seed_${key}$`);
  assert.equal(parts.length, 3, `Expected one Pixel SQL seed document for ${key}`);
  return JSON.parse(parts[1]);
};
