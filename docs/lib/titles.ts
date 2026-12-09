// The title a page has in the browser tab, search results and share cards. Most pages use their
// own title; where two pages share one ("Networks" in Concepts and in Guides), each also names the
// part of the guide it is in, so search engines do not take them for the same page.
import { source } from './source';

let shared: Set<string> | undefined;

/** Titles more than one page has. */
function sharedTitles(): Set<string> {
  if (shared) return shared;
  const seen = new Set<string>();
  shared = new Set();
  for (const page of source.getPages()) {
    if (seen.has(page.data.title)) shared.add(page.data.title);
    seen.add(page.data.title);
  }
  return shared;
}

/** `Networks (Concepts)` where the title is shared, else the title itself. */
export function documentTitle(page: { slugs: string[]; data: { title: string } }): string {
  const { title } = page.data;
  if (!sharedTitles().has(title) || page.slugs.length === 0) return title;
  const above = source.getPage(page.slugs.slice(0, -1)) ?? source.getPage(page.slugs.slice(0, 1));
  return above && above.data.title !== title ? `${title} (${above.data.title})` : title;
}
