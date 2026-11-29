// What the check scripts share: finding and reading the pages, and their command-line switches.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse as parseYaml } from 'yaml';

/** The docs folder and the repository it is in. */
export const root = fileURLToPath(new URL('..', import.meta.url));
export const repository = join(root, '..');
export const content = join(root, 'content/docs');

/** `--strict` turns a report into a failure; `--list` prints every line of it. */
export const strict = process.argv.includes('--strict');
export const list = process.argv.includes('--list');

export function walk(path, out = []) {
  if (statSync(path).isDirectory()) for (const name of readdirSync(path).sort()) walk(join(path, name), out);
  else out.push(path);
  return out;
}

/** Every page: its path below content/docs, its frontmatter, its body and the whole source. */
export function pages() {
  return walk(content)
    .filter((file) => file.endsWith('.mdx'))
    .map((file) => {
      const source = readFileSync(file, 'utf8').replaceAll('\r\n', '\n');
      const head = source.match(/^---\n([\s\S]*?)\n---\n?/);
      let data = {};
      try {
        data = (head && parseYaml(head[1])) || {};
      } catch {
        // check-mdx.mjs reports broken frontmatter.
      }
      return {
        path: relative(content, file).split(sep).join('/'),
        data,
        body: head ? source.slice(head[0].length) : source,
        /** Lines before the body, to report line numbers of the file. */
        offset: head ? head[0].split('\n').length - 1 : 0,
      };
    });
}

/** `count` things, in words: `1 page`, `3 pages`. */
export function plural(count, word) {
  return `${count} ${word}${count === 1 ? '' : 's'}`;
}

/** Prints the first lines of a report, or all of them with `--list`. */
export function printLines(lines, limit = 8) {
  for (const line of list ? lines : lines.slice(0, limit)) console.log(`  ${line}`);
  if (!list && lines.length > limit) console.log(`  … and ${lines.length - limit} more (--list shows all)`);
}

/** Ends a report: it fails the check only with `--strict`. */
export function finish(problems) {
  if (problems > 0 && strict) process.exitCode = 1;
}
