import { ArrowRight } from 'lucide-react';
import Link from 'next/link';
import type { ReactNode } from 'react';
import type { IllustrationKey } from '@/lib/illustrations';
import type { Level } from '@/lib/levels';
import { Illustration } from './illustration';
import { LevelBadge } from './level-badge';

interface FeatureCardProps {
  title: string;
  /** Where the card leads. Without it the card is not a link. */
  href?: string;
  illustration?: IllustrationKey;
  level?: Level;
  description?: string;
  children?: ReactNode;
}

/** A picture, a title and a sentence, lifting a little under the pointer when it is a link. */
export function FeatureCard({ title, href, illustration, level, description, children }: FeatureCardProps) {
  const inside = (
    <>
      {illustration ? <Illustration name={illustration} alt="" size="sm" className="mb-1" /> : null}
      <div className="flex flex-wrap items-center gap-2">
        <span className="font-semibold text-fd-foreground">{title}</span>
        {level ? <LevelBadge level={level} /> : null}
      </div>
      {description ? <p className="m-0 text-sm leading-relaxed text-fd-muted-foreground">{description}</p> : null}
      {children ? <div className="text-sm leading-relaxed text-fd-muted-foreground">{children}</div> : null}
      {href ? <ArrowRight aria-hidden className="sim-card-arrow" /> : null}
    </>
  );
  return href ? (
    <Link href={href} className="sim-card sim-card-link not-prose">
      {inside}
    </Link>
  ) : (
    <div className="sim-card not-prose">{inside}</div>
  );
}

/** Feature cards side by side: one column on a phone, up to `cols` on a wide screen. */
export function FeatureCards({ children, cols = 3 }: { children: ReactNode; cols?: 2 | 3 | 4 }) {
  const wide = { 2: 'sm:grid-cols-2', 3: 'sm:grid-cols-2 lg:grid-cols-3', 4: 'sm:grid-cols-2 lg:grid-cols-4' }[cols];
  return <div className={`not-prose my-6 grid grid-cols-1 gap-4 ${wide}`}>{children}</div>;
}
