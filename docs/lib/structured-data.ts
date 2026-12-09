// What the site tells search engines and AI tools about itself, as schema.org structured data:
// Simulacra is a free desktop app, the site is its guide, and each page is an article in that
// guide with a place in it (its breadcrumbs). Tutorials are also marked as step-by-step how-tos.
import type { TOCItemType } from 'fumadocs-core/toc';
import { getRelease, systems } from './downloads';
import { absoluteUrl, cardPath, homeCardPath, pageUrl, siteName, siteTagline } from './site';
import { source } from './source';
import { supportLinks } from './support';
import { lastUpdated } from './updated';

const appId = `${absoluteUrl('/')}#app`;
const siteId = `${absoluteUrl('/')}#site`;

/** The maker: their website, GitHub and Ko-fi. */
const maker = {
  '@type': 'Person',
  '@id': `${supportLinks.website}/#person`,
  name: 'raitucarp',
  url: supportLinks.website,
  sameAs: [supportLinks.maker, supportLinks.kofi],
};

/** The app itself: free, for Windows, macOS and Linux, with its newest files. */
export function appSchema() {
  const release = getRelease();
  return {
    '@type': 'SoftwareApplication',
    '@id': appId,
    name: siteName,
    description:
      'A desktop app for your notes and ideas. Write short thoughts, keep the books you read beside them, and let AI thinkers you design answer, question and connect them.',
    applicationCategory: 'ProductivityApplication',
    applicationSubCategory: 'Note-taking',
    operatingSystem: systems.map((system) => system.name).join(', '),
    softwareVersion: release.version,
    datePublished: release.date,
    downloadUrl: release.files.map((file) => file.url),
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    isAccessibleForFree: true,
    image: absoluteUrl(homeCardPath),
    screenshot: absoluteUrl('/screenshots/light/timeline-busy.webp'),
    url: absoluteUrl('/'),
    license: ['https://opensource.org/license/mit', 'https://www.apache.org/licenses/LICENSE-2.0'],
    codeRepository: 'https://github.com/raitucarp/simulacra',
    author: maker,
  };
}

/** The site as a whole: the guide to the app. */
export function siteSchema() {
  return {
    '@type': 'WebSite',
    '@id': siteId,
    name: siteName,
    alternateName: siteTagline,
    url: absoluteUrl('/'),
    inLanguage: 'en',
    about: { '@id': appId },
    dateModified: lastUpdated(),
  };
}

/** The home page: the app and the site, as one graph. */
export function homeSchema() {
  return { '@context': 'https://schema.org', '@graph': [appSchema(), siteSchema()] };
}

interface GuidePage {
  url: string;
  slugs: string[];
  data: { title: string; description?: string; toc: TOCItemType[] };
}

/** Docs › Section › … › this page, by the titles of the pages above it. */
function breadcrumbs(page: GuidePage) {
  const trail = [];
  for (let depth = 0; depth <= page.slugs.length; depth++) {
    const above = source.getPage(page.slugs.slice(0, depth));
    if (above) trail.push({ name: above.data.title, url: pageUrl(above.url) });
  }
  return {
    '@type': 'BreadcrumbList',
    itemListElement: trail.map((item, index) => ({
      '@type': 'ListItem',
      position: index + 1,
      name: item.name,
      item: item.url,
    })),
  };
}

/** A tutorial's steps: the sections of the page, in order. */
function howTo(page: GuidePage, url: string) {
  const steps = page.data.toc.filter((item) => item.depth === 2);
  if (page.slugs[0] !== 'tutorials' || page.slugs.length < 2 || steps.length < 2) return [];
  return [
    {
      '@type': 'HowTo',
      name: page.data.title,
      description: page.data.description,
      url,
      tool: { '@type': 'HowToTool', name: siteName },
      step: steps.map((step, index) => ({
        '@type': 'HowToStep',
        position: index + 1,
        name: typeof step.title === 'string' ? step.title : `Step ${index + 1}`,
        url: `${url}${step.url}`,
      })),
    },
  ];
}

/** A guide page: an article about the app, where it sits in the guide, and its steps for tutorials. */
export function pageSchema(page: GuidePage, updated: string | undefined) {
  const url = pageUrl(page.url);
  const article = {
    '@type': 'TechArticle',
    '@id': `${url}#article`,
    headline: page.data.title,
    description: page.data.description,
    url,
    mainEntityOfPage: url,
    image: absoluteUrl(cardPath(page.slugs)),
    inLanguage: 'en',
    dateModified: updated,
    isPartOf: { '@id': siteId },
    about: { '@id': appId },
    author: { '@id': maker['@id'] },
    publisher: { '@type': 'Organization', name: siteName, logo: absoluteUrl('/logo.png') },
  };
  return {
    '@context': 'https://schema.org',
    '@graph': [article, breadcrumbs(page), ...howTo(page, url)],
  };
}
