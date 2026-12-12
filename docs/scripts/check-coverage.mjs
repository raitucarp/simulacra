// Which page covers each command, settings tab and keyboard shortcut of the app. The lists come from
// the app itself: the command registry, the settings tabs, the keymap and its English texts.
// Usage: node scripts/check-coverage.mjs [--list] [--strict]
// --list prints the whole matrix. Reports; fails only with --strict. An unreadable list always fails.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { finish, list, pages, plural, printLines, repository } from './check-shared.mjs';

const read = (path) => readFileSync(join(repository, path), 'utf8');
const source = {
  ids: read('src/ui/features/command_palette/registry/ids.rs'),
  specs: read('src/ui/features/command_palette/registry/specs.rs'),
  tabs: read('src/ui/features/settings/tabs.rs'),
  keymap: read('src/ui/keymap/shortcuts.rs'),
  groups: read('src/ui/keymap/groups.rs'),
  english: read('locales/en.yml'),
};

/** English texts with a full key on their own line (`palette.cmd.go_tasks: "Go to Tasks"`). */
const texts = new Map(
  [...source.english.matchAll(/^([\w.]+): "((?:[^"\\]|\\.)*)"/gm)].map(([, key, text]) => [key, text.replaceAll('\\"', '"')]),
);

/** Variant → wire key of every command. */
const commandKeys = new Map([...source.ids.matchAll(/^\s{4}(\w+) => "(\w+)",/gm)].map(([, variant, key]) => [variant, key]));
const hidden = new Set([...source.specs.matchAll(/action\(C::(\w+),[^)]*\bPlanned\)/g)].map((match) => match[1]));

const commands = [...commandKeys]
  .filter(([variant]) => !hidden.has(variant))
  .map(([variant, key]) => ({ kind: 'Command', key, variant, title: texts.get(`palette.cmd.${key}`) }));

const tabs = [...source.tabs.matchAll(/Self::\w+ => "(\w+)",/g)].map(([, id]) => ({
  kind: 'Settings tab',
  key: id,
  title: texts.get(`prefs.section.${id}.title`),
}));

const keyNames = { secondary: 'Ctrl', ctrl: 'Ctrl', shift: 'Shift', alt: 'Alt', escape: 'Esc', enter: 'Enter', space: 'Space', tab: 'Tab' };
const arrows = { up: '↑', down: '↓', left: '←', right: '→' };

/** `secondary-shift-p` as the guide writes it: `Ctrl+Shift+P`. */
function chord(keys) {
  // A chord ending in the minus key (`secondary--`) keeps that minus as its last key.
  const parts = keys.endsWith('--') ? [...keys.slice(0, -2).split('-'), '-'] : keys.split('-');
  return parts
    .map((part) => keyNames[part] ?? arrows[part] ?? (/^f\d+$/.test(part) ? part.toUpperCase() : part.length === 1 ? part.toUpperCase() : part))
    .join('+');
}

/** What a shortcut does, in the app's words. */
function purpose(call) {
  const command = call.match(/C::(\w+)/)?.[1];
  const reach = call.match(/K::(\w+)/)?.[1];
  if (reach) return reach;
  if (command) return texts.get(`palette.cmd.${commandKeys.get(command)}`) ?? command;
  return [...call.split(', KeyScope')[0].matchAll(/::(\w+)/g)].at(-1)?.[1] ?? '';
}

const shortcuts = [];
const table = source.keymap.slice(source.keymap.indexOf('pub const SHORTCUTS'));
for (const [, how, rawKeys, rest] of table.matchAll(/\b(shell|palette|scoped|stream|reach)\("([^"]+)",\s*(?=([^\n]*))/g)) {
  const keys = rawKeys.replaceAll("\\\\", "\\"); // a Rust string: `\\` is one backslash
  // A palette row names its key (`P::Next`); a scoped one its target and the place it works in.
  const call = rest.split(/\),?\s*(?:shell|scoped|palette|stream|reach)\("/)[0];
  const scope = how === 'shell' ? 'anywhere' : how === 'palette' ? 'the palette' : how === 'stream' ? 'the posts' : call.match(/(?:KeyScope|W)::(\w+)/)?.[1] ?? '';
  shortcuts.push({ kind: 'Shortcut', key: `${chord(keys)} (${scope})`, chord: chord(keys), title: purpose(call) });
}

const lists = { commands, tabs, shortcuts };
for (const [name, items] of Object.entries(lists)) {
  const untitled = items.filter((item) => !item.title);
  if (items.length < 10 || untitled.length) {
    console.error(`✗ could not read the ${name} from the app's source (${items.length} found, ${untitled.map((item) => item.key).join(', ') || 'none'} without a name)`);
    process.exit(1);
  }
}

const everyPage = pages().map((page) => ({
  path: page.path,
  text: `${page.data.title ?? ''}\n${page.data.description ?? ''}\n${page.body}`.replaceAll('&amp;', '&').replaceAll('’', "'").toLowerCase(),
}));

const escape = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** Whether a page shows a chord: as one shortcut, or as single keys. */
function showsChord(text, keys) {
  const low = keys.toLowerCase();
  if (text.includes(`keys="${low}"`)) return true;
  const single = low.split('+');
  if (single.length === 1) return text.includes(`<kbd>${low}</kbd>`);
  return new RegExp(single.map((key) => `<kbd>${escape(key)}</kbd>`).join('\\s*\\+\\s*')).test(text);
}

const pagesOf = (item) => {
  if (item.kind === 'Shortcut') return everyPage.filter((page) => showsChord(page.text, item.chord));
  const title = item.title.replaceAll('’', "'").toLowerCase();
  if (item.kind === 'Settings tab') {
    // A tab's name is often an ordinary word, so a page must show it as a label or be about it.
    const words = [`<uilabel>${title}</uilabel>`, `settings › ${title}`, `**${title}**`, `title: ${title}`];
    return everyPage.filter((page) => words.some((word) => page.text.includes(word)) || page.text.startsWith(`${title}\n`));
  }
  const pattern = new RegExp(`(?<!\\w)${escape(title)}(?!\\w)`);
  return everyPage.filter((page) => pattern.test(page.text));
};

let missing = 0;
console.log('Coverage of the app by the guide:');
for (const items of Object.values(lists)) {
  const rows = items.map((item) => ({ ...item, pages: pagesOf(item).map((page) => page.path) }));
  const uncovered = rows.filter((row) => row.pages.length === 0);
  const referenceOnly = rows.filter((row) => row.pages.length > 0 && row.pages.every((path) => path.startsWith('reference/')));
  missing += uncovered.length;
  console.log(
    ` ${items[0].kind}s: ${rows.length - uncovered.length} of ${rows.length} covered` +
      (referenceOnly.length ? `, ${referenceOnly.length} only in the reference` : ''),
  );
  const name = (row) => (row.kind === 'Shortcut' ? `${row.key}: ${row.title}` : `${row.title} (${row.key})`);
  printLines(uncovered.map((row) => `no page: ${name(row)}`), 12);
  if (list) {
    for (const row of rows.filter((one) => one.pages.length)) {
      const shown = row.pages.slice(0, 4).join(', ');
      console.log(`  ${name(row)} → ${shown}${row.pages.length > 4 ? ` and ${row.pages.length - 4} more` : ''}`);
    }
  }
}
if (missing) console.log(` ${plural(missing, 'item')} without a page`);
finish(missing);
