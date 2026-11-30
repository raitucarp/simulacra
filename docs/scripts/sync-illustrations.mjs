// Copies the drawings the site uses from the app's Flat pack and lists them with their size.
// It looks for keys in the pages and in the site's own source.
// Usage: node scripts/sync-illustrations.mjs
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { pages, repository, root, walk } from './check-shared.mjs';

const pack = join(repository, 'assets/packs/flat');
const shown = join(root, 'public/illustrations');
const listFile = join(root, 'lib/illustrations.ts');
const used = new Set();

for (const { data, body } of pages()) {
  if (data.illustration) used.add(data.illustration);
  for (const tag of body.matchAll(/<Illustration\b[^>]*?\bname="([^"]+)"/g)) used.add(tag[1]);
  for (const [, key] of body.matchAll(/\billustration="([^"]+)"/g)) used.add(key);
}
for (const folder of ['app', 'components', 'lib'])
  for (const file of walk(join(root, folder)).filter((name) => /\.tsx?$/.test(name) && name !== listFile))
    for (const [, key] of readFileSync(file, 'utf8').matchAll(/['"]([a-z_]+(?:\/[a-z0-9_]+)+)['"]/g))
      if (existsSync(join(pack, `${key}.webp`))) used.add(key);

/** Width and height of a WebP file, from its first chunk. */
function size(file) {
  const bytes = readFileSync(file);
  const kind = bytes.toString('latin1', 12, 16);
  if (kind === 'VP8X') return [bytes.readUIntLE(24, 3) + 1, bytes.readUIntLE(27, 3) + 1];
  if (kind === 'VP8L') {
    const bits = bytes.readUInt32LE(21);
    return [(bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1];
  }
  return [bytes.readUInt16LE(26) & 0x3fff, bytes.readUInt16LE(28) & 0x3fff];
}

const keys = [...used].sort();
const missing = keys.filter((key) => !existsSync(join(pack, `${key}.webp`)));
const lines = keys
  .filter((key) => !missing.includes(key))
  .map((key) => {
    const to = join(shown, `${key}.webp`);
    mkdirSync(dirname(to), { recursive: true });
    copyFileSync(join(pack, `${key}.webp`), to);
    return `  '${key}': [${size(to).join(', ')}],`;
  });
for (const file of walk(shown)) {
  const key = relative(shown, file).split(sep).join('/').replace(/\.webp$/, '');
  if (!used.has(key)) rmSync(file);
}

const before = readFileSync(listFile, 'utf8');
const start = before.indexOf('export const illustrations = {');
const end = before.indexOf('} as const', start);
writeFileSync(listFile, `${before.slice(0, start)}export const illustrations = {\n${lines.join('\n')}\n${before.slice(end)}`);

for (const key of missing) console.error(`✗ no drawing ${key} in the Flat pack`);
console.log(`${lines.length} drawings`);
if (missing.length) process.exitCode = 1;
