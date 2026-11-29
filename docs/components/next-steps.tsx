import { ArrowRight } from 'lucide-react';
import Link from 'next/link';
import type { ReactNode } from 'react';
import { pageLook } from '@/lib/page-look';
import { source } from '@/lib/source';
import { Illustration } from './illustration';
import { LevelBadge } from './level-badge';

/** The page at `/docs/…`, if there is one. */
function pageAt(href: string) {
  const path = href.split('#')[0].replace(/^\/docs\/?/, '').replace(/\/$/, '');
  return source.getPage(path === '' ? [] : path.split('/'));
}

interface NextStepProps {
  href: string;
  /** Title and description are the page's own unless given. */
  title?: string;
  description?: string;
}

/** One card: the page's picture, level, title and description. */
export function NextStep({ href, title, description }: NextStepProps) {
  const page = pageAt(href);
  const look = page ? pageLook(page) : undefined;
  return (
    <Link href={href} className="sim-card sim-card-link not-prose flex-row! items-center gap-4!">
      {look ? <Illustration name={look.illustration} alt="" size="xs" className="shrink-0" /> : null}
      <span className="flex min-w-0 flex-1 flex-col gap-1">
        <span className="flex flex-wrap items-center gap-2">
          <span className="font-semibold text-fd-foreground">{title ?? page?.data.title ?? href}</span>
          {look?.level ? <LevelBadge level={look.level} /> : null}
        </span>
        <span className="line-clamp-2 text-sm text-fd-muted-foreground">{description ?? page?.data.description}</span>
      </span>
      <ArrowRight aria-hidden className="sim-card-arrow static! shrink-0" />
    </Link>
  );
}

/** Where to go after this page: two to four `NextStep` cards. */
export function NextSteps({ title = 'Next steps', children }: { title?: string; children: ReactNode }) {
  return (
    <section className="not-prose mt-10" aria-label={title}>
      <h2 className="mb-3 text-lg font-semibold tracking-tight">{title}</h2>
      <div className="grid grid-cols-1 gap-3 lg:grid-cols-2">{children}</div>
    </section>
  );
}
