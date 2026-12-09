import { createMDX } from 'fumadocs-mdx/next';
import { releaseVariable, resolveRelease } from './lib/downloads.ts';
import { resolveUpdated, updatedVariable } from './lib/updated.ts';

// The site is served at the root of https://simulacra.raitucarp.name, so the base path is empty.
// The deploy workflow passes the one GitHub Pages reports, which is "/simulacra" only when the
// repository has no custom domain and Pages serves it from /<repository>.
const basePath = process.env.DOCS_BASE_PATH ?? '';

// The newest release is asked for once, before the build starts. Every worker that renders pages
// inherits the answer, so all pages link to the same files.
process.env[releaseVariable] ??= JSON.stringify(await resolveRelease());

// When each page last changed, read from git once for the same reason: the sitemap, the page's
// "Updated" line and its structured data all show the same date.
process.env[updatedVariable] ??= JSON.stringify(resolveUpdated(import.meta.dirname));

// The origin of the published site, for canonical links, the sitemap and share cards. The deploy
// workflow passes the one GitHub Pages reports; local builds use the custom domain.
const siteOrigin = process.env.DOCS_SITE_ORIGIN || 'https://simulacra.raitucarp.name';

/** @type {import('next').NextConfig} */
const config = {
  output: 'export',
  basePath,
  trailingSlash: true,
  reactStrictMode: true,
  images: { unoptimized: true },
  env: { NEXT_PUBLIC_BASE_PATH: basePath, NEXT_PUBLIC_SITE_ORIGIN: siteOrigin },
  turbopack: { root: import.meta.dirname },
  // Next 16 writes an AGENTS.md into the project on `next dev`; this site does not want one.
  agentRules: false,
};

const withMDX = createMDX();

export default withMDX(config);
