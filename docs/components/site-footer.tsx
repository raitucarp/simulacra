import { Heart } from 'lucide-react';
import Link from 'next/link';
import { withBasePath } from '@/lib/base-path';
import { repoUrl } from '@/lib/layout.shared';
import { makerHandle, supportLinks } from '@/lib/support';

const links = [
  { text: 'Install', href: '/docs/getting-started' },
  { text: 'First steps', href: '/docs/getting-started/first-steps' },
  { text: 'Guide', href: '/docs' },
  { text: 'Glossary', href: '/docs/reference/glossary' },
  { text: 'Troubleshooting', href: '/docs/reference/troubleshooting' },
];

/** The foot of the home page. */
export function SiteFooter() {
  return (
    <footer className="border-t">
      <div className="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-x-8 gap-y-4 px-5 py-8 text-sm text-fd-muted-foreground">
        <span className="flex items-center gap-2 font-medium text-fd-foreground">
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img src={withBasePath('/logo.png')} alt="" width={20} height={20} className="rounded-md" />
          Simulacra
        </span>
        <nav aria-label="Footer" className="flex flex-wrap gap-x-5 gap-y-2">
          {links.map((link) => (
            <Link key={link.href} href={link.href} className="transition-colors hover:text-fd-foreground">
              {link.text}
            </Link>
          ))}
          <a href={repoUrl} className="transition-colors hover:text-fd-foreground">
            GitHub
          </a>
        </nav>
      </div>
      <div className="mx-auto flex w-full max-w-6xl flex-wrap items-center justify-between gap-x-8 gap-y-3 border-t px-5 py-5 text-sm text-fd-muted-foreground">
        <span>
          Made by{' '}
          <a href={supportLinks.maker} rel="noopener author" className="font-medium text-fd-foreground hover:text-fd-primary">
            {makerHandle}
          </a>{' '}
          ·{' '}
          <a href={supportLinks.website} rel="noopener" className="hover:text-fd-foreground">
            raitucarp.name
          </a>
        </span>
        <a href={supportLinks.kofi} rel="noopener" className="inline-flex items-center gap-1.5 font-medium text-fd-primary hover:underline">
          <Heart aria-hidden className="size-4" />
          Support Simulacra on Ko-fi
        </a>
      </div>
    </footer>
  );
}
