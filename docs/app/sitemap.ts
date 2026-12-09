// /sitemap.xml: every page of the site with the day it last changed, so search engines find new
// and changed pages without waiting to follow links.
import type { MetadataRoute } from 'next';
import { absoluteUrl, pageUrl } from '@/lib/site';
import { source } from '@/lib/source';
import { lastUpdated, updatedOf } from '@/lib/updated';

export const dynamic = 'force-static';

export default function sitemap(): MetadataRoute.Sitemap {
  const home = { url: absoluteUrl('/'), lastModified: lastUpdated(), priority: 1 };
  const pages = source.getPages().map((page) => ({
    url: pageUrl(page.url),
    lastModified: updatedOf(page.path),
    // The start of each part of the guide first, then the pages in it.
    priority: page.slugs.length <= 1 ? 0.8 : 0.6,
  }));
  return [home, ...pages];
}
