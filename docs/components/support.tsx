import { AtSign, Coffee, Globe } from 'lucide-react';
import type { ReactNode } from 'react';
import { makerHandle, supportLinks } from '@/lib/support';

/** The Ko-fi button: the one way to give money to the project. */
export function KofiButton({ className = '' }: { className?: string }) {
  return (
    <a href={supportLinks.kofi} className={`sim-btn not-prose ${className}`} rel="noopener">
      <Coffee aria-hidden className="size-4" />
      Support on Ko-fi
    </a>
  );
}

function Pill({ href, icon, children }: { href: string; icon: ReactNode; children: ReactNode }) {
  return (
    <a
      href={href}
      rel="noopener"
      className="inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-sm font-medium transition-colors hover:border-fd-primary hover:text-fd-primary"
    >
      {icon}
      {children}
    </a>
  );
}

/** Who makes it, and the links to them. */
export function MakerLinks() {
  return (
    <span className="not-prose flex flex-wrap items-center gap-2">
      <Pill href={supportLinks.maker} icon={<AtSign aria-hidden className="size-4" />}>
        {makerHandle}
      </Pill>
      <Pill href={supportLinks.website} icon={<Globe aria-hidden className="size-4" />}>
        raitucarp.name
      </Pill>
    </span>
  );
}

/** A card asking for support, with the Ko-fi button and the maker's links. */
export function SupportCard({ title = 'Support Simulacra', children }: { title?: string; children?: ReactNode }) {
  return (
    <div className="sim-card not-prose my-6 flex flex-col items-start gap-3">
      <span className="text-lg font-semibold">{title}</span>
      <p className="text-sm text-fd-muted-foreground">
        {children ??
          'Simulacra is free, with no ads and no account, and made by one person. If it helps you think, you can buy them a coffee.'}
      </p>
      <div className="flex flex-wrap items-center gap-3">
        <KofiButton />
        <MakerLinks />
      </div>
    </div>
  );
}
