import { ArrowLeft } from 'lucide-react';
import { findNeighbour } from 'fumadocs-core/page-tree';
import Link from 'next/link';
import type { Level } from '@/lib/levels';
import type { IllustrationKey } from '@/lib/illustrations';
import { source } from '@/lib/source';
import { CompactDownload } from './download';
import { Illustration } from './illustration';
import { LevelBadge } from './level-badge';
import { NextStep } from './next-steps';

interface PageHeaderProps {
  title: string;
  description?: string;
  illustration: IllustrationKey;
  level?: Level;
  /** When the page last changed (ISO date), shown under the description. */
  updated?: string;
}

const dayFormat = new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' });

/** The top of a guide page: its title and level beside the picture of its section. */
export function PageHeader({ title, description, illustration, level, updated }: PageHeaderProps) {
  return (
    <header className="sim-page-header">
      <div className="relative z-10 flex min-w-0 flex-1 flex-col items-start gap-2">
        {level ? <LevelBadge level={level} /> : null}
        <h1 className="text-[1.65rem] leading-tight font-semibold tracking-tight text-balance [overflow-wrap:anywhere] md:text-[2rem]">
          {title}
        </h1>
        {description ? (
          <p className="text-[15px] leading-relaxed text-fd-muted-foreground md:text-base">{description}</p>
        ) : null}
        {updated ? (
          <p className="text-xs text-fd-muted-foreground">
            Updated <time dateTime={updated}>{dayFormat.format(new Date(updated))}</time>
          </p>
        ) : null}
      </div>
      <Illustration name={illustration} alt="" size="md" className="relative z-10 shrink-0 max-sm:w-24" eager />
    </header>
  );
}

/** The bottom of a guide page: the next page as a card, the one before it, and the download. */
export function PageEnd({ url }: { url: string }) {
  const { previous, next } = findNeighbour(source.getPageTree(), url);
  return (
    <footer className="not-prose mt-12 flex flex-col gap-4">
      {next ? (
        <nav aria-label="Keep reading" className="flex flex-col gap-3">
          <span className="text-sm font-medium text-fd-muted-foreground">Keep reading</span>
          <NextStep href={next.url} />
        </nav>
      ) : null}
      <div className="flex flex-wrap items-center justify-between gap-3 border-t pt-4 text-sm text-fd-muted-foreground">
        {previous ? (
          <Link href={previous.url} className="inline-flex items-center gap-1.5 transition-colors hover:text-fd-foreground">
            <ArrowLeft aria-hidden className="size-4" />
            {previous.name}
          </Link>
        ) : (
          <span />
        )}
        <span className="inline-flex flex-wrap items-center gap-3">
          Don’t have Simulacra yet?
          <CompactDownload />
        </span>
      </div>
    </footer>
  );
}
