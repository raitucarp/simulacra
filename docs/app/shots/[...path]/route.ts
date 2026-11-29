// Smaller copies of the wide captures, made once while the site is built and served as plain files:
// /shots/<width>/<theme>/<id>.webp. Phones load those instead of the full window.
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { copyWidthsOf, shotPath, shots, type ShotTheme } from '@/lib/shots';

export const dynamic = 'force-static';
export const dynamicParams = false;

interface Context {
  params: Promise<{ path: string[] }>;
}

export function generateStaticParams(): { path: string[] }[] {
  return Object.entries(shots).flatMap(([id, info]) => {
    const themes: ShotTheme[] = info.light ? ['dark', 'light'] : ['dark'];
    return themes.flatMap((theme) =>
      copyWidthsOf(info).map((width) => ({ path: [String(width), theme, `${id}.webp`] })),
    );
  });
}

export async function GET(_request: Request, { params }: Context): Promise<Response> {
  const [width, theme, name] = (await params).path;
  const id = name.replace(/\.webp$/, '');
  const original = await readFile(join(process.cwd(), 'public', shotPath(id, theme as ShotTheme)));
  return new Response(new Uint8Array(await shrink(original, Number(width))), {
    headers: { 'content-type': 'image/webp' },
  });
}

/** `image` at `width` pixels, or as it is where Next's own image library (sharp) is not installed. */
async function shrink(image: Buffer, width: number): Promise<Buffer> {
  const sharp = await import('sharp').then((module) => module.default).catch(() => undefined);
  if (!sharp) return image;
  return sharp(image).resize({ width }).webp({ quality: 84 }).toBuffer();
}
