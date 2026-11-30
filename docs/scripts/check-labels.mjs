// Checks that every label the pages quote (<UiLabel>) is a text of the app (locales/en.yml).
// Usage: node scripts/check-labels.mjs [--list] [--strict]      Reports; fails only with --strict.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { parse as parseYaml } from 'yaml';
import { finish, pages, plural, printLines, repository, root } from './check-shared.mjs';

const { allow } = JSON.parse(readFileSync(join(root, 'scripts/labels.json'), 'utf8'));
const texts = new Set();
const patterns = [];

/** Quotes, dots and spaces as one kind, so that typography does not matter. */
function plain(text) {
  return text
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&')
    .replace(/\\([{}<>|])/g, '$1')
    .replace(/<[^>]+>/g, '')
    .replace(/[“”]/g, '"')
    .replace(/[‘’]/g, "'")
    .replace(/\.\.\./g, '…')
    .replace(/\s+/g, ' ')
    .trim();
}

function collect(value) {
  if (typeof value === 'object' && value) Object.values(value).forEach(collect);
  else if (typeof value === 'string') {
    const text = plain(value);
    texts.add(text);
    // The text without the number or name at its end: "Earned on %{date}", "Parts planned (optional)".
    texts.add(text.replace(/\s*(?:\([^)]*\)|%\{\w+\})[.:]?$/, '').replace(/:$/, ''));
    if (!text.includes('%{')) return;
    const parts = text.split(/%\{\w+\}/).map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    if (parts.join('').replace(/[\W_]/g, '').length > 2) patterns.push(new RegExp(`^${parts.join('.*?')}$`));
  }
}
collect(parseYaml(readFileSync(join(repository, 'locales/en.yml'), 'utf8')));

/** Case and a closing colon do not matter: the app shows some headings in capitals. */
function bare(text) {
  return text.toLowerCase().replace(/:$/, '');
}
const bares = new Set([...texts].map(bare));
const whole = [...bares].join('\n');

/** A label with "…" or "(n)" where the app puts a name or a number. */
function shortened(label) {
  if (!/…|\(n\)/.test(label)) return false;
  const parts = bare(label).split(/…|(?<=\()n(?=\))/).map((part) => part.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
  return parts.join('').length > 4 && new RegExp(parts.join('.*'), 'm').test(whole);
}

/** A label the app shows: a text of it, several joined by a dot, or nothing but figures and signs. */
function known(label) {
  if (!/\p{L}/u.test(label) || bares.has(bare(label)) || allow.includes(label) || shortened(label)) return true;
  if (patterns.some((pattern) => pattern.test(label))) return true;
  const parts = label.split(' · ');
  return parts.length > 1 && parts.every((part) => known(part) || known(part.replace(/^…|…$/g, '').trim()));
}

const problems = [];
for (const { path, body } of pages()) {
  const unknown = new Set();
  for (const [, quoted] of body.matchAll(/<UiLabel>([\s\S]*?)<\/UiLabel>/g)) {
    const label = plain(quoted);
    if (!known(label)) unknown.add(label);
  }
  if (unknown.size) problems.push(`${path}: ${[...unknown].join(' | ')}`);
}

if (problems.length) {
  console.log(`Labels: ${plural(problems.length, 'page')} with labels the app does not have`);
  printLines(problems, 5);
} else console.log('Labels OK');
finish(problems.length);
