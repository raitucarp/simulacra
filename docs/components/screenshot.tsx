import type { ReactNode } from 'react';
import { ImageZoom } from 'fumadocs-ui/components/image-zoom';
import { withBasePath } from '@/lib/base-path';
import { shotPath, shots, shotSrcSet, type ShotInfo, type ShotTheme } from '@/lib/shots';

type Size = 'full' | 'md' | 'sm';

/** The widest a picture of each size is drawn, in pixels. */
const sizeWidth: Record<Size, number> = { full: 900, md: 560, sm: 360 };

interface ShotImageProps {
  id: string;
  alt: string;
  theme: ShotTheme;
  info: ShotInfo;
  /** The widest it is drawn, for the browser to pick a copy. */
  drawn: number;
  eager?: boolean;
}

function ShotImage({ id, alt, theme, info, drawn, eager }: ShotImageProps) {
  return (
    // eslint-disable-next-line @next/next/no-img-element
    <img
      src={withBasePath(shotPath(id, theme))}
      srcSet={shotSrcSet(id, theme)}
      sizes={`(max-width: ${drawn + 32}px) calc(100vw - 2rem), ${drawn}px`}
      alt={alt}
      width={info.width}
      height={info.height}
      loading={eager ? 'eager' : 'lazy'}
      fetchPriority={eager ? 'high' : undefined}
      decoding="async"
      className="block h-auto w-full"
    />
  );
}

/** The themes a capture exists in, each in an element shown only in that theme. */
function ByTheme({ info, children }: { info: ShotInfo; children: (theme: ShotTheme) => ReactNode }) {
  if (!info.light) return children('dark');
  return (
    <>
      <div className="dark:hidden">{children('light')}</div>
      <div className="hidden dark:block">{children('dark')}</div>
    </>
  );
}

/** A capture on its own, without frame or zoom, in the reader's theme. */
export function PlainShot({ id, alt, drawn, eager }: { id: string; alt: string; drawn: number; eager?: boolean }) {
  const info = shots[id];
  if (!info) throw new Error(`there is no screenshot "${id}"`);
  return (
    <ByTheme info={info}>
      {(theme) => (
        <ShotImage id={id} alt={alt} theme={theme} info={info} drawn={Math.min(drawn, info.width)} eager={eager && !info.light} />
      )}
    </ByTheme>
  );
}

interface ScreenshotProps {
  /** The capture id (`capture/shots/*.json`), served from `/screenshots/<id>.webp`. */
  id: string;
  /** What the image shows, for screen readers and when it cannot load. */
  alt: string;
  caption?: ReactNode;
  /** `full` for whole windows, `md` for panels and dialogs, `sm` for single controls. */
  size?: Size;
}

/**
 * A framed capture of the app in the reader's theme, centred and never drawn larger than it is.
 * Click it, or press Enter on it, to see it full screen: the arrow keys move between the pictures
 * of the page and Esc closes it.
 */
export function Screenshot({ id, alt, caption, size }: ScreenshotProps) {
  const info = shots[id];
  const resolved: Size = size ?? (info && info.width < 700 ? (info.width < 420 ? 'sm' : 'md') : 'full');
  const drawn = Math.min(sizeWidth[resolved], info?.width ?? sizeWidth[resolved]);

  return (
    <figure className="not-prose sim-shot" style={{ maxWidth: drawn }}>
      <div className="sim-shot-frame">
        {info ? (
          <ByTheme info={info}>
            {(theme) => (
              <ImageZoom src={withBasePath(shotPath(id, theme))} alt={alt} width={info.width} height={info.height} caption={caption}>
                <ShotImage id={id} alt={alt} theme={theme} info={info} drawn={drawn} />
              </ImageZoom>
            )}
          </ByTheme>
        ) : (
          <div className="flex aspect-[16/10] items-center justify-center p-6 text-center text-sm text-fd-muted-foreground">
            {alt}
          </div>
        )}
      </div>
      {caption ? (
        <figcaption className="mt-2 text-center text-[13px] leading-snug text-fd-muted-foreground">{caption}</figcaption>
      ) : null}
    </figure>
  );
}

/** Two or three small captures side by side (stacked on phones). */
export function ScreenshotGrid({ children, cols = 2 }: { children: ReactNode; cols?: 2 | 3 }) {
  return (
    <div className={`not-prose my-6 grid grid-cols-1 items-start gap-4 ${cols === 3 ? 'sm:grid-cols-3' : 'sm:grid-cols-2'} [&>figure]:my-0`}>
      {children}
    </div>
  );
}
