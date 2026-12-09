import { defineConfig, defineDocs } from 'fumadocs-mdx/config';
import { pageSchema } from 'fumadocs-core/source/schema';
import { z } from 'zod';
import { levels } from './lib/levels';

/** Components that only show a picture. */
const pictureTags = new Set(['Screenshot', 'ScreenshotGrid', 'PlainShot', 'Illustration', 'LevelBadge']);
/** Components that only style or group their words. */
const textTags = new Set(['UiLabel', 'Kbd', 'Steps', 'Step']);

export const docs = defineDocs({
  dir: 'content/docs',
  docs: {
    // Each page as plain Markdown too, for /llms.txt and the .md copies AI tools read: pictures are
    // left out (their words are in the text around them) and labels and keys become plain text.
    postprocess: {
      includeProcessedMarkdown: {
        output: 'string',
        headingIds: false,
        filterElement: (node) => {
          if (node.type !== 'mdxJsxFlowElement' && node.type !== 'mdxJsxTextElement') return true;
          if (pictureTags.has(node.name ?? '')) return false;
          return textTags.has(node.name ?? '') ? 'children-only' : true;
        },
      },
    },
    schema: pageSchema.extend({
      /** Who the page is for. Without it, the level of its section (`lib/sections.ts`). */
      level: z.enum(levels).optional(),
      /** The picture in the page header, by its key. Without it, the one of its section. */
      illustration: z.string().optional(),
    }),
  },
});

export default defineConfig();
