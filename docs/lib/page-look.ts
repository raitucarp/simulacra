import { illustrations, type IllustrationKey } from './illustrations';
import type { Level } from './levels';
import { sectionOf, type Section } from './sections';

interface PageLike {
  slugs: string[];
  data: { illustration?: string; level?: Level };
}

/** The header picture and level of a page: its own frontmatter first, then its section's. */
export function pageLook(page: PageLike): Section {
  const section = sectionOf(page.slugs);
  const { illustration, level } = page.data;
  if (illustration !== undefined && !(illustration in illustrations)) {
    throw new Error(`/docs/${page.slugs.join('/')}: there is no illustration "${illustration}"`);
  }
  return {
    illustration: (illustration as IllustrationKey | undefined) ?? section.illustration,
    level: level ?? section.level,
  };
}
