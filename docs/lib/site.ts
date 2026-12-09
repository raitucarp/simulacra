// Where the site lives, for the addresses search engines, link previews and AI tools are given:
// canonical links, the sitemap, share cards and structured data all need full URLs.
import { basePath } from './base-path';

/**
 * The origin the site is served from. The deploy workflow passes the one GitHub Pages reports, so
 * a github.io address is used if the custom domain is ever removed.
 */
export const siteOrigin = (process.env.NEXT_PUBLIC_SITE_ORIGIN ?? 'https://simulacra.raitucarp.name').replace(/\/$/, '');

export const siteName = 'Simulacra';

/** The one-line pitch, used where a page has no description of its own. */
export const siteTagline = 'Simulacra: a second brain on your own computer';

/** `path` (starting with `/`) as a full URL, with the base path. */
export function absoluteUrl(path: string): string {
  return `${siteOrigin}${basePath}${path}`;
}

/** The address of a guide page as the site serves it (every page ends in `/`). */
export function pageUrl(url: string): string {
  return absoluteUrl(url.endsWith('/') ? url : `${url}/`);
}

/** The share card of a guide page: `/og/docs/<slugs>/image.png`. */
export function cardPath(slugs: string[]): string {
  return `/og/docs/${[...slugs, 'image.png'].join('/')}`;
}

/** The share card of the home page. */
export const homeCardPath = '/og/site.png';

/** The plain Markdown copy of a guide page, for AI tools: `/md/<slugs>.md`, `/md/index.md` for the start. */
export function markdownPath(slugs: string[]): string {
  return slugs.length === 0 ? '/md/index.md' : `/md/${slugs.join('/')}.md`;
}
