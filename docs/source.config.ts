import { defineConfig, defineDocs } from 'fumadocs-mdx/config';
import { pageSchema } from 'fumadocs-core/source/schema';
import { z } from 'zod';
import { levels } from './lib/levels';

export const docs = defineDocs({
  dir: 'content/docs',
  docs: {
    schema: pageSchema.extend({
      /** Who the page is for. Without it, the level of its section (`lib/sections.ts`). */
      level: z.enum(levels).optional(),
      /** The picture in the page header, by its key. Without it, the one of its section. */
      illustration: z.string().optional(),
    }),
  },
});

export default defineConfig();
