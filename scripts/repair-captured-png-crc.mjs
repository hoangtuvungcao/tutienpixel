import { createHash, randomUUID } from 'node:crypto';
import { readFile, rename, unlink, writeFile } from 'node:fs/promises';
import { fileURLToPath, pathToFileURL } from 'node:url';
import path from 'node:path';

export const capturedPngCrcRepairs = Object.freeze({
  'assets/items/item_tay_ue_thao_32x32.png': {
    capturedSha256: '51a008dabc577d547421eba5f97bd2fd6fa49a96cd5192b6beeef1dffb93699d',
    repairedSha256: '6d0ad99df1a02fce0e61313a1158a283377dff3cbefd5cb06cf234d43c9651c8',
  },
  'assets/objects/tay_ue_thao_1_32x32.png': {
    capturedSha256: '2b389dea72e8d64ad05cfdf9ddd03373c73d54ac140936822e93a2e7c81bdac9',
    repairedSha256: '6986a708ca02e8b86df803e8b58bf119e61bde6d42eaf9cfa63c44cae6bf0239',
  },
  'assets/objects/tay_ue_thao_2_32x32.png': {
    capturedSha256: '5914a9da0f80497ee0fe831af6b3bff5313e843815dd706987a383bd97df643b',
    repairedSha256: '9806cc6641bee02f9d8693d43d89a7267f5c4844f2bdf50eca098cd6e8adb872',
  },
  'assets/objects/tay_ue_thao_3_32x32.png': {
    capturedSha256: 'db888a4210da72611dc2294893932a3d12b57a312c09eb31c0bd5393757d2418',
    repairedSha256: '9f219198a7c5ac79ddbe2e856744c2035974c71f5315c2e7029a4f1aadc46db5',
  },
  'assets/objects/tay_ue_thao_sheet_96x32.png': {
    capturedSha256: '2d49df99cf92f7ab4290699952f5e4a806fb5c4670af6f8093d09e37123bf4da',
    repairedSha256: '6930fa9801296d6ea06456f80f6deed549e47571549e2cae8162893de53b40ff',
  },
});

const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);

function sha256(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

function crc32(bytes) {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = crc & 1 ? 0xedb88320 ^ (crc >>> 1) : crc >>> 1;
  }
  return (crc ^ 0xffffffff) >>> 0;
}

export function repairPngCrc(bytes) {
  if (!Buffer.isBuffer(bytes) || bytes.length < signature.length || !bytes.subarray(0, 8).equals(signature)) {
    throw new Error('Invalid PNG signature');
  }
  const repaired = Buffer.from(bytes);
  let offset = 8;
  let sawHeader = false;
  let sawData = false;
  let sawEnd = false;
  while (offset < repaired.length) {
    if (offset + 12 > repaired.length) throw new Error('Truncated PNG chunk');
    const length = repaired.readUInt32BE(offset);
    const end = offset + 12 + length;
    if (end > repaired.length) throw new Error('Truncated PNG chunk body');
    const type = repaired.toString('ascii', offset + 4, offset + 8);
    if (!/^[A-Za-z]{4}$/.test(type)) throw new Error('Invalid PNG chunk type');
    if (type === 'IHDR') {
      if (offset !== 8 || length !== 13 || sawHeader) throw new Error('Invalid PNG header');
      sawHeader = true;
    }
    if (type === 'IDAT') sawData = true;
    repaired.writeUInt32BE(crc32(repaired.subarray(offset + 4, offset + 8 + length)), offset + 8 + length);
    offset = end;
    if (type === 'IEND') {
      if (length !== 0 || offset !== repaired.length) throw new Error('Invalid PNG end chunk');
      sawEnd = true;
      break;
    }
  }
  if (!sawHeader || !sawData || !sawEnd) throw new Error('Incomplete PNG');
  return repaired;
}

export function validatePngCrc(bytes) {
  try {
    return repairPngCrc(bytes).equals(bytes);
  } catch {
    return false;
  }
}

async function main() {
  const mode = process.argv[2];
  if (!['--check', '--repair'].includes(mode) || process.argv.length !== 3) {
    throw new Error('Usage: node scripts/repair-captured-png-crc.mjs [--check|--repair]');
  }
  const root = fileURLToPath(new URL('../web/', import.meta.url));
  const failures = [];
  for (const [asset, hashes] of Object.entries(capturedPngCrcRepairs)) {
    const file = path.join(root, asset);
    const source = await readFile(file);
    const sourceHash = sha256(source);
    if (sourceHash === hashes.repairedSha256) {
      if (!validatePngCrc(source)) failures.push(`${asset}: repaired image still has invalid PNG checksums`);
      continue;
    }
    if (sourceHash !== hashes.capturedSha256) {
      failures.push(`${asset}: unexpected source SHA-256 ${sourceHash}`);
      continue;
    }
    const repaired = repairPngCrc(source);
    if (sha256(repaired) !== hashes.repairedSha256) {
      failures.push(`${asset}: repaired SHA-256 did not match the reviewed value`);
      continue;
    }
    if (mode === '--check') {
      failures.push(`${asset}: PNG chunk CRCs need repair`);
      continue;
    }
    const temporary = `${file}.repair-${randomUUID()}`;
    try {
      await writeFile(temporary, repaired, { flag: 'wx' });
      await rename(temporary, file);
      console.log(`${asset}: repaired chunk CRCs; pixel payload unchanged`);
    } finally {
      await unlink(temporary).catch(() => {});
    }
  }
  for (const failure of failures) console.error(failure);
  console.log(`PNG CRC repair check: ${Object.keys(capturedPngCrcRepairs).length} exact captured assets.`);
  if (failures.length) process.exitCode = 1;
}

if (process.argv[1] && pathToFileURL(path.resolve(process.argv[1])).href === import.meta.url) await main();
