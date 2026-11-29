import type { ReactNode } from 'react';
import type { IllustrationKey } from '@/lib/illustrations';
import { Download } from './download';
import { Illustration } from './illustration';

interface HeroProps {
  title: string;
  /** A short line above the title. */
  eyebrow?: string;
  illustration?: IllustrationKey;
  /** What the illustration shows; empty when the title already says it. */
  alt?: string;
  /** Adds the download buttons under the text. */
  download?: boolean;
  children?: ReactNode;
}

/** A wide opening panel for the first page of a section: gradient, title, words and a picture. */
export function Hero({ title, eyebrow, illustration, alt = '', download, children }: HeroProps) {
  return (
    <section className="sim-band sim-band-hero not-prose my-6">
      <div className="relative z-10 flex flex-col-reverse items-start gap-4 md:flex-row md:items-center md:justify-between">
        <div className="flex min-w-0 flex-col gap-3">
          {eyebrow ? <span className="text-sm font-medium text-fd-primary">{eyebrow}</span> : null}
          <p className="m-0 text-2xl font-semibold tracking-tight text-balance md:text-3xl">{title}</p>
          {children ? <div className="max-w-xl leading-relaxed text-fd-muted-foreground">{children}</div> : null}
          {download ? <Download /> : null}
        </div>
        {illustration ? <Illustration name={illustration} alt={alt} size="lg" className="sim-float shrink-0 max-md:w-36" eager /> : null}
      </div>
    </section>
  );
}
