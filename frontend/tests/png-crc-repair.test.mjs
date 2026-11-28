import assert from 'node:assert/strict';
import { deflateSync } from 'node:zlib';
import test from 'node:test';
import { repairPngCrc, validatePngCrc } from '../../scripts/repair-captured-png-crc.mjs';

function crc32(bytes) {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = crc & 1 ? 0xedb88320 ^ (crc >>> 1) : crc >>> 1;
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function chunk(type, payload) {
  const body = Buffer.concat([Buffer.from(type), payload]);
  const result = Buffer.alloc(body.length + 8);
  result.writeUInt32BE(payload.length, 0);
  body.copy(result, 4);
  result.writeUInt32BE(crc32(body), body.length + 4);
  return result;
}

function tinyPng() {
  const header = Buffer.alloc(13);
  header.writeUInt32BE(1, 0);
  header.writeUInt32BE(1, 4);
  header[8] = 8;
  header[9] = 6;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(Buffer.from([0, 255, 0, 0, 255]))),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

function chunkPayload(png, name) {
  let offset = 8;
  while (offset < png.length) {
    const length = png.readUInt32BE(offset);
    const type = png.toString('ascii', offset + 4, offset + 8);
    if (type === name) return png.subarray(offset + 8, offset + 8 + length);
    offset += length + 12;
  }
  return null;
}

test('repair restores PNG chunk CRCs without changing compressed image data', () => {
  const source = tinyPng();
  const corrupt = Buffer.from(source);
  let offset = 8;
  while (offset < corrupt.length) {
    const length = corrupt.readUInt32BE(offset);
    corrupt.writeUInt32BE(0xffffffff, offset + 8 + length);
    offset += length + 12;
  }

  assert.equal(validatePngCrc(source), true);
  assert.equal(validatePngCrc(corrupt), false);
  const repaired = repairPngCrc(corrupt);
  assert.equal(validatePngCrc(repaired), true);
  assert.deepEqual(repaired, source);
  assert.deepEqual(chunkPayload(repaired, 'IDAT'), chunkPayload(corrupt, 'IDAT'));
});

test('repair rejects unknown, truncated and trailing PNG data', () => {
  const source = tinyPng();
  assert.throws(() => repairPngCrc(Buffer.from('not a png')), /signature/);
  assert.throws(() => repairPngCrc(source.subarray(0, -3)), /Truncated PNG chunk/);
  assert.throws(() => repairPngCrc(Buffer.concat([source, Buffer.from([0])])), /Invalid PNG end chunk/);
});
