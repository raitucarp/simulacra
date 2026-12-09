// Checks what search engines and AI tools read. Without --built: every page has a title short
// enough for a results page and a description of its own (50 to 200 characters). With --built,
// after `npm run build`: every page in out/ has its canonical address, a share card that exists,
// structured data that parses, a Markdown copy and a line in the sitemap; robots.txt, llms.txt and
// the 404 page are as they should be.
// Usage: node scripts/check-seo.mjs [--built] [--list] [--strict]      Reports; fails only with --strict.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { finish, pages, plural, printLines, root } from './check-shared.mjs';

const built = process.argv.includes('--built');
const out = join(root, 'out');
const problems = [];
const all = pages();

/** The slugs of a page file: `guides/rules/index.mdx` → `guides/rules`, `index.mdx` → ``. */
function slugOf(path) {
  return path.replace(/\.mdx$/, '').replace(/(^|\/)index$/, '');
}

// Titles get " · Simulacra" after them; results pages cut at about 60 characters.
const descriptions = new Map();
for (const { path, data } of all) {
  const title = String(data.title ?? '');
  const description = String(data.description ?? '');
  if (title.length > 50) problems.push(`${path}: the title is ${title.length} characters; keep it to 50`);
  if (description.length < 50 || description.length > 200) {
    problems.push(`${path}: the description is ${description.length} characters; write 50 to 200`);
  }
  if (descriptions.has(description)) problems.push(`${path}: same description as ${descriptions.get(description)}`);
  descriptions.set(description, path);
}

function read(file) {
  const path = join(out, file);
  return existsSync(path) ? readFileSync(path, 'utf8') : undefined;
}

/** The content of `<meta property|name="key">` or the href of `<link rel="key">` in `html`. */
function head(html, attribute, key, value) {
  const tag = html.match(new RegExp(`<(?:meta|link)[^>]*${attribute}="${key}"[^>]*>`))?.[0];
  return tag?.match(new RegExp(`${value}="([^"]*)"`))?.[1];
}

/** The path of a full site URL, without the origin. */
function pathOf(url) {
  return url ? new URL(url).pathname : undefined;
}

function checkPage(label, file, expectedPath, types) {
  const html = read(file);
  if (!html) return problems.push(`${label}: ${file} was not built`);
  const canonical = head(html, 'rel', 'canonical', 'href');
  if (pathOf(canonical) !== expectedPath) problems.push(`${label}: canonical is ${canonical ?? 'missing'}`);
  if (!head(html, 'name', 'description', 'content')) problems.push(`${label}: no meta description`);
  const image = pathOf(head(html, 'property', 'og:image', 'content'));
  if (!image || !existsSync(join(out, image))) problems.push(`${label}: share card ${image ?? 'missing'} was not built`);
  const scripts = [...html.matchAll(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/g)];
  const found = new Set();
  for (const [, json] of scripts) {
    try {
      for (const node of JSON.parse(json)['@graph'] ?? []) found.add(node['@type']);
    } catch {
      problems.push(`${label}: structured data does not parse`);
    }
  }
  for (const type of types) if (!found.has(type)) problems.push(`${label}: no ${type} in the structured data`);
  return canonical;
}

if (built) {
  if (!existsSync(out)) {
    console.error('check-seo --built: out/ is missing; run `npm run build` first.');
    process.exit(1);
  }
  const sitemap = read('sitemap.xml') ?? '';
  const listed = new Set([...sitemap.matchAll(/<loc>([^<]+)<\/loc>/g)].map(([, url]) => pathOf(url)));
  checkPage('home', 'index.html', '/', ['SoftwareApplication', 'WebSite']);
  for (const { path } of all) {
    const slug = slugOf(path);
    const url = slug ? `/docs/${slug}/` : '/docs/';
    const canonical = checkPage(path, join(url, 'index.html'), url, ['TechArticle', 'BreadcrumbList']);
    if (canonical && !listed.has(url)) problems.push(`${path}: not in sitemap.xml`);
    if (!existsSync(join(out, 'md', `${slug || 'index'}.md`))) problems.push(`${path}: no Markdown copy`);
  }
  if (!/^Sitemap: \S+\/sitemap\.xml$/m.test(read('robots.txt') ?? '')) problems.push('robots.txt does not name the sitemap');
  for (const file of ['llms.txt', 'llms-full.txt']) if (!read(file)?.trim()) problems.push(`${file} is missing or empty`);
  if (!/<meta name="robots" content="noindex/.test(read('404.html') ?? '')) problems.push('404.html is not marked noindex');
}

const what = built ? `${plural(all.length, 'page')} and the built site` : plural(all.length, 'page');
console.log(problems.length ? `SEO: ${plural(problems.length, 'problem')} in ${what}` : `SEO: OK (${what})`);
printLines(problems);
finish(problems.length);
