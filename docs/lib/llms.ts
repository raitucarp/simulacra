// The guide in plain Markdown for AI assistants and coding tools: /llms.txt lists every page with
// a link to its Markdown copy (/md/<page>.md), and /llms-full.txt holds every page in one file.
import { llms } from 'fumadocs-core/source';
import { absoluteUrl, markdownPath, pageUrl } from './site';
import { source } from './source';
import { updatedOf } from './updated';

type GuidePage = ReturnType<typeof source.getPages>[number];

/** The slugs of a guide URL (`/docs/guides/rules` → `['guides', 'rules']`). */
function slugsOf(url: string): string[] {
  return url.replace(/^\/docs\/?/, '').split('/').filter(Boolean);
}

/** One page as Markdown: its title, summary, address and date, then its text. */
export async function pageMarkdown(page: GuidePage): Promise<string> {
  const updated = updatedOf(page.path);
  const head = [
    `# ${page.data.title}`,
    page.data.description ? `> ${page.data.description}` : undefined,
    `Source: ${pageUrl(page.url)}${updated ? `\nUpdated: ${updated.slice(0, 10)}` : ''}`,
  ].filter(Boolean);
  return `${head.join('\n\n')}\n\n${(await page.data.getText('processed')).trim()}\n`;
}

export const guideText = llms(source, {
  renderPage: pageMarkdown,
  renderUrl: (item) => absoluteUrl(markdownPath(slugsOf(item.url))),
  // One llms.txt for the whole guide: it is small enough to list every page.
  section: () => false,
});

/** The page a Markdown copy is for, by the slugs of its path (`guides/rules.md`, `index.md`). */
export function pageOfMarkdown(path: string[]): GuidePage | undefined {
  const slugs = [...path];
  slugs[slugs.length - 1] = slugs[slugs.length - 1].replace(/\.md$/, '');
  return source.getPage(slugs.length === 1 && slugs[0] === 'index' ? [] : slugs);
}

/** Every Markdown copy's path, for the static build. */
export function markdownParams(): { path: string[] }[] {
  return source.getPages().map((page) => ({ path: markdownPath(page.slugs).slice('/md/'.length).split('/') }));
}
