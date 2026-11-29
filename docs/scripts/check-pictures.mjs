// Checks that every page has at least one illustration and one screenshot, each screenshot in both
// themes, and that no illustration or capture is used that does not exist.
// Usage: node scripts/check-pictures.mjs [--list] [--strict]
// Reports; fails only with --strict. A picture that does not exist always fails.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { finish, pages, plural, printLines, root, walk } from './check-shared.mjs';

const shots = JSON.parse(readFileSync(join(root, 'components/screenshots.json'), 'utf8'));
const pack = join(root, 'public/illustrations');
const files = new Set(
  walk(pack).map((file) => file.slice(pack.length + 1).replaceAll('\\', '/').replace(/\.webp$/, '')),
);
const declared = new Set(
  [...readFileSync(join(root, 'lib/illustrations.ts'), 'utf8').matchAll(/^ {2}'([\w/]+)': \[/gm)].map((match) => match[1]),
);

const broken = [];
for (const key of declared) if (!files.has(key)) broken.push(`lib/illustrations.ts: public/illustrations/${key}.webp is missing`);
for (const key of files) if (!declared.has(key)) broken.push(`public/illustrations/${key}.webp is not in lib/illustrations.ts`);

const withoutIllustration = [];
const withoutShot = [];
const darkOnly = new Set();
const missingFiles = new Set();

const all = pages();
for (const page of all) {
  const used = [
    ...[...page.body.matchAll(/<Illustration\b[^>]*?\bname="([^"]+)"/g)].map((match) => match[1]),
    ...[...page.body.matchAll(/<(?:Hero|FeatureCard)\b[^>]*?\billustration="([^"]+)"/g)].map((match) => match[1]),
    ...(page.data.illustration ? [page.data.illustration] : []),
  ];
  for (const key of used) if (!declared.has(key)) broken.push(`${page.path}: there is no illustration "${key}"`);
  if (used.length === 0) withoutIllustration.push(page.path);

  const captures = [...page.body.matchAll(/<Screenshot\b[^>]*?\bid="([^"]+)"/g)].map((match) => match[1]);
  if (captures.length === 0) withoutShot.push(page.path);
  for (const id of captures) {
    if (!existsSync(join(root, `public/screenshots/${id}.webp`))) missingFiles.add(id);
    else if (!shots[id]?.light) darkOnly.add(id);
  }
}

const problems = withoutIllustration.length + withoutShot.length + darkOnly.size + missingFiles.size;
if (problems + broken.length === 0) console.log(`Pictures OK (${plural(all.length, 'page')})`);
else {
  console.log(`Pictures, on ${plural(all.length, 'page')}:`);
  console.log(` ${plural(withoutIllustration.length, 'page')} without an illustration of its own (the header shows its section's)`);
  printLines(withoutIllustration, 3);
  console.log(` ${plural(withoutShot.length, 'page')} without a screenshot`);
  printLines(withoutShot, 3);
  console.log(` ${plural(darkOnly.size, 'screenshot')} without a light twin`);
  printLines([...darkOnly].sort(), 3);
  if (missingFiles.size) {
    console.log(` ${plural(missingFiles.size, 'screenshot')} not captured yet`);
    printLines([...missingFiles].sort(), 3);
  }
}
for (const line of broken) console.error(`✗ ${line}`);
if (broken.length) process.exitCode = 1;
finish(problems);
