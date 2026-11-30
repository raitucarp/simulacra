// The captures of the app, and the smaller copies the build makes of the wide ones.
import manifest from '@/components/screenshots.json';
import { withBasePath } from './base-path';

/** One captured image: its size and whether a light-theme capture exists beside the dark one. */
export interface ShotInfo {
  width: number;
  height: number;
  light?: boolean;
}

export const shots = manifest as Record<string, ShotInfo>;

/** Captures at least this wide get smaller copies; the rest are small already. */
const wideFrom = 900;
const copyWidths = [640, 960];

/** Widths of the smaller copies of a capture, narrowest first. */
export function copyWidthsOf(info: ShotInfo): number[] {
  return info.width < wideFrom ? [] : copyWidths.filter((width) => width < info.width * 0.85);
}

export type ShotTheme = 'dark' | 'light';

/** Where the full-size capture is, below `public/`. */
export function shotPath(id: string, theme: ShotTheme): string {
  return theme === 'light' ? `/screenshots/light/${id}.webp` : `/screenshots/${id}.webp`;
}

/** `srcset` of a capture: its smaller copies (`app/shots`) and itself. Nothing for small captures. */
export function shotSrcSet(id: string, theme: ShotTheme): string | undefined {
  const info = shots[id];
  const copies = info ? copyWidthsOf(info) : [];
  if (!info || copies.length === 0) return undefined;
  const smaller = copies.map((width) => `${withBasePath(`/shots/${width}/${theme}/${id}.webp`)} ${width}w`);
  return [...smaller, `${withBasePath(shotPath(id, theme))} ${info.width}w`].join(', ');
}
