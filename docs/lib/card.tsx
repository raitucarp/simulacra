// The share card of a page: the picture a chat app, a social site or a search result shows beside a
// link. 1200 × 630, drawn once while the site is built, in the site's own colours with the page's
// own illustration.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { ImageResponse } from 'next/og';
import { illustrations, type IllustrationKey } from './illustrations';
import { levelNames, type Level } from './levels';

export const cardSize = { width: 1200, height: 630 };

interface CardProps {
  title: string;
  description?: string;
  /** The part of the guide the page is in, or nothing on the home page. */
  section?: string;
  level?: Level;
  illustration: IllustrationKey;
}

/** `text` cut at a word to at most `max` characters. */
function clip(text: string, max: number): string {
  if (text.length <= max) return text;
  return `${text.slice(0, text.lastIndexOf(' ', max - 1))}…`;
}

async function dataUrl(file: string): Promise<string> {
  const bytes = await readFile(join(process.cwd(), 'public', file));
  return `data:image/png;base64,${bytes.toString('base64')}`;
}

/**
 * An illustration as a PNG data URL: the card renderer cannot read WebP, so it is converted with
 * Next's own image library (sharp). Without sharp the card goes without its picture.
 */
async function pictureUrl(key: IllustrationKey): Promise<string | undefined> {
  const sharp = await import('sharp').then((module) => module.default).catch(() => undefined);
  if (!sharp) return undefined;
  const png = await sharp(join(process.cwd(), 'public', 'illustrations', `${key}.webp`)).png().toBuffer();
  return `data:image/png;base64,${png.toString('base64')}`;
}

/** The card as a PNG response. */
export async function renderCard({ title, description, section, level, illustration }: CardProps): Promise<Response> {
  const [logo, picture] = await Promise.all([
    dataUrl('logo.png'),
    pictureUrl(illustration),
  ]);
  // The picture fills at most 380 × 440, keeping its own shape.
  const [w, h] = illustrations[illustration];
  const scale = Math.min(380 / w, 440 / h);
  const titleSize = title.length > 48 ? 56 : title.length > 28 ? 66 : 78;
  return new ImageResponse(
    <div
      style={{
        display: 'flex',
        width: '100%',
        height: '100%',
        padding: '64px 72px',
        background:
          'radial-gradient(circle at 12% 0%, hsl(262 83% 30%), transparent 55%), radial-gradient(circle at 100% 100%, hsl(199 89% 22%), transparent 50%), #0c0c0e',
        color: 'white',
        fontFamily: 'sans-serif',
      }}
    >
      <div style={{ display: 'flex', flexDirection: 'column', flex: 1, minWidth: 0, paddingRight: 48 }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: 18, fontSize: 30, color: 'hsl(250 20% 80%)' }}>
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img src={logo} width={56} height={56} style={{ borderRadius: 14 }} alt="" />
          <span style={{ fontWeight: 600, color: 'white' }}>Simulacra</span>
          {section ? <span>· {section}</span> : null}
        </div>
        <div
          style={{
            display: 'flex',
            marginTop: 'auto',
            fontSize: titleSize,
            fontWeight: 700,
            lineHeight: 1.08,
            letterSpacing: '-0.02em',
            backgroundImage: 'linear-gradient(100deg, hsl(258 92% 86%), white 45%, hsl(195 90% 82%))',
            backgroundClip: 'text',
            color: 'transparent',
          }}
        >
          {clip(title, 70)}
        </div>
        {description ? (
          <div style={{ display: 'flex', marginTop: 24, fontSize: 28, lineHeight: 1.4, color: 'hsl(240 6% 72%)' }}>
            {clip(description, 150)}
          </div>
        ) : null}
        <div style={{ display: 'flex', alignItems: 'center', gap: 16, marginTop: 'auto', fontSize: 24 }}>
          {level ? (
            <span
              style={{
                display: 'flex',
                padding: '6px 18px',
                borderRadius: 999,
                background: 'linear-gradient(120deg, hsl(262 83% 56%), hsl(243 75% 56%))',
                fontWeight: 600,
              }}
            >
              {levelNames[level]}
            </span>
          ) : null}
          <span style={{ color: 'hsl(240 6% 60%)' }}>simulacra.raitucarp.name</span>
        </div>
      </div>
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          width: 400,
        }}
      >
        {/* eslint-disable-next-line @next/next/no-img-element */}
        {picture ? <img src={picture} width={Math.round(w * scale)} height={Math.round(h * scale)} alt="" /> : null}
      </div>
    </div>,
    cardSize,
  );
}
