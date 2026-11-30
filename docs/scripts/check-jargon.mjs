// Looks for words ordinary readers do not know (scripts/jargon.json) in the pages. The app's own
// labels (<UiLabel>), the names of the example data, keys, code blocks, addresses and file paths are left alone.
// Usage: node scripts/check-jargon.mjs [--list] [--strict]      Reports; fails only with --strict.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { finish, pages, plural, printLines, root } from './check-shared.mjs';

const { words, allow } = JSON.parse(readFileSync(join(root, 'scripts/jargon.json'), 'utf8'));

const escape = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const patterns = words.map(({ match, say }) => ({
  match,
  say,
  pattern: new RegExp(`(?<![\\w-])${escape(match)}(?:s|es)?(?![\\w-])`, /[A-Z]/.test(match) ? 'g' : 'gi'),
}));

/** `text` with everything that is not prose blanked out, keeping its length and lines. */
function prose(text) {
  const blank = (found) => found.replace(/[^\n]/g, ' ');
  return text
    .replace(/^```[\s\S]*?^```/gm, blank)
    .replace(/<UiLabel>[\s\S]*?<\/UiLabel>/g, blank)
    .replace(/Distributed Systems & Rust|Async Runtimes & Lockless Channels/g, blank)
    .replace(/<(?:Kbd|Shortcut)\b[^>]*?(?:\/>|>[^<]*<\/Kbd>)/g, blank)
    .replace(/`[^`\n]*`/g, blank)
    .replace(/\]\([^)]*\)/g, blank)
    .replace(/\b(?:alt|href|id|src|name|items|value|keys|illustration)=(?:"[^"]*"|\{[^}]*\})/g, blank)
    .replace(/https?:\/\/[^\s)"'<>]+/g, blank)
    .replace(/<\/?[A-Za-z][\w.]*/g, blank);
}

const perWord = new Map();
const perPage = [];
let total = 0;

for (const page of pages()) {
  const allowed = new Set(allow[page.path] ?? []);
  const head = `${page.data.title ?? ''}\n${page.data.description ?? ''}`;
  const lines = prose(page.body).split('\n');
  const found = [];
  for (const { match, say, pattern } of patterns) {
    if (allowed.has(match)) continue;
    const inHead = (head.match(pattern) ?? []).length;
    let first = inHead ? 'title or description' : '';
    let count = inHead;
    lines.forEach((line, at) => {
      const hits = (line.match(pattern) ?? []).length;
      if (hits && !first) first = `line ${at + 1 + page.offset}`;
      count += hits;
    });
    if (count === 0) continue;
    found.push({ match, count, first });
    const word = perWord.get(match) ?? { match, say, count: 0, pages: 0 };
    word.count += count;
    word.pages++;
    perWord.set(match, word);
    total += count;
  }
  if (found.length) perPage.push({ path: page.path, found, count: found.reduce((sum, one) => sum + one.count, 0) });
}

if (total === 0) console.log('Jargon OK');
else {
  console.log(`Jargon: ${total} uses of ${plural(perWord.size, 'word')} on ${plural(perPage.length, 'page')}`);
  console.log(' Most used:');
  const byCount = [...perWord.values()].sort((a, b) => b.count - a.count);
  printLines(byCount.map((word) => `${word.match} (${word.count} on ${plural(word.pages, 'page')}): ${word.say}`));
  console.log(' Pages with the most:');
  perPage.sort((a, b) => b.count - a.count);
  printLines(
    perPage.map((page) => `${page.path}: ${page.found.map((one) => `${one.match} ×${one.count} (${one.first})`).join(', ')}`),
    5,
  );
}
finish(total);
