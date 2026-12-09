import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { CompactDownload } from '@/components/download';
import { withBasePath } from './base-path';
import { repository } from './downloads';

export const repoUrl = `https://github.com/${repository}`;

export function baseOptions(): BaseLayoutProps {
  return {
    nav: {
      title: (
        <span className="flex items-center gap-2 font-semibold tracking-tight">
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img src={withBasePath('/logo.png')} alt="" width={22} height={22} className="rounded-md" />
          <span className="max-[22rem]:sr-only">Simulacra</span>
        </span>
      ),
      // Below the wide layouts the header has no room for its links, so the button stands here.
      children: (
        <div className="sim-nav-download">
          <CompactDownload />
        </div>
      ),
    },
    githubUrl: repoUrl,
    links: [
      { text: 'Start here', url: '/docs/getting-started', active: 'nested-url' },
      { text: 'Guide', url: '/docs', active: 'url' },
      { text: 'Support', url: '/docs/support', active: 'url' },
      { type: 'custom', on: 'nav', secondary: true, children: <CompactDownload className="max-lg:hidden" /> },
    ],
  };
}
