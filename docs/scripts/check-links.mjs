// Checks that every internal link (/docs/... or #...) in the pages and meta.json files leads to a page,
// and to a heading of it when the link names one.
// Usage: node scripts/check-links.mjs
import { readFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { content, pages, plural, walk } from './check-shared.mjs';

/** A heading as its address, the way the site writes it. */
function slug(heading) {
  return heading
    .replace(/<[^>]+>/g, '')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/&[a-z]+;/g, '')
    .trim()
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s_-]/gu, '')
    .replace(/\s/g, '-');
}

const all = new Map();
for (const { path, body } of pages()) {
  const prose = body.replace(/^```[\s\S]*?^```/gm, '');
  const seen = new Map();
  const headings = new Set();
  for (const [, heading] of prose.matchAll(/^#{1,6}\s+(.+)$/gm)) {
    const base = slug(heading);
    const times = seen.get(base) ?? 0;
    seen.set(base, times + 1);
    headings.add(times ? `${base}-${times}` : base);
  }
  all.set(path.replace(/\.mdx$/, '').replace(/(^|\/)index$/, ''), { path, body, headings });
}

let problems = 0;
function report(from, link) {
  console.error(`✗ ${from}: ${link}`);
  problems++;
}

for (const [own, { path, body }] of all)
  for (const [, link] of body.matchAll(/(?:\]\(|href=")((?:\/docs|#)[^)"\s]*)/g)) {
    const [address, heading] = link.split('#');
    const target = all.get(address ? address.replace(/^\/docs\/?/, '').replace(/\/$/, '') : own);
    if (!target || (heading && !target.headings.has(heading))) report(path, link);
  }
for (const file of walk(content).filter((name) => name.endsWith('meta.json')))
  for (const [, link] of readFileSync(file, 'utf8').matchAll(/\]\((\/docs[^)#\s]*)/g))
    if (!all.has(link.replace(/^\/docs\/?/, '').replace(/\/$/, ''))) report(relative(content, file).split(sep).join('/'), link);

if (problems) {
  console.error(`${plural(problems, 'broken link')}`);
  process.exitCode = 1;
} else console.log('Links OK');
