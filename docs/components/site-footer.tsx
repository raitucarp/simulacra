import Link from 'next/link';
import { withBasePath } from '@/lib/base-path';
import { repoUrl } from '@/lib/layout.shared';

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
    </footer>
  );
}
