import { withBasePath } from '@/lib/base-path';
import { illustrations, type IllustrationKey } from '@/lib/illustrations';

type Size = 'xs' | 'sm' | 'md' | 'lg';

const sizeClass: Record<Size, string> = {
  xs: 'w-14',
  sm: 'w-24',
  md: 'w-40',
  lg: 'w-64',
};

interface IllustrationProps {
  /** The key of the picture in the app's Flat pack, for example `spot/writing`. */
  name: IllustrationKey;
  /** What it shows. Leave it empty only when the words beside it already say the same. */
  alt: string;
  size?: Size;
  /** `stage` draws a soft glow behind it (the default); `plain` shows the drawing alone. */
  look?: 'stage' | 'plain';
  className?: string;
  /** Load at once instead of when it scrolls near (for pictures at the top of a page). */
  eager?: boolean;
}

/** A drawing from the app's own pack. The soft stage behind it keeps dark lines readable on dark. */
export function Illustration({ name, alt, size = 'md', look = 'stage', className = '', eager }: IllustrationProps) {
  const [width, height] = illustrations[name];
  return (
    <span
      className={`not-prose inline-block max-w-full align-middle ${look === 'stage' ? 'sim-stage' : ''} ${sizeClass[size]} ${className}`}
    >
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img
        src={withBasePath(`/illustrations/${name}.webp`)}
        alt={alt}
        width={width}
        height={height}
        loading={eager ? 'eager' : 'lazy'}
        decoding="async"
        className="block h-auto w-full"
      />
    </span>
  );
}

/** An illustration standing between paragraphs, centred, with an optional caption. */
export function IllustrationFigure({
  caption,
  ...props
}: Omit<IllustrationProps, 'className' | 'eager'> & { caption?: string }) {
  return (
    <figure className="not-prose my-6 flex flex-col items-center gap-2 text-center">
      <Illustration {...props} />
      {caption ? <figcaption className="text-[13px] text-fd-muted-foreground">{caption}</figcaption> : null}
    </figure>
  );
}
