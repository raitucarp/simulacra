// The share card of the home page: /og/site.png.
import { renderCard } from '@/lib/card';

export const dynamic = 'force-static';

export function GET(): Promise<Response> {
  return renderCard({
    title: 'A second brain on your own computer',
    description:
      'Write short thoughts and let AI thinkers you design answer and connect them. Free for Windows, macOS and Linux.',
    illustration: 'splash/brand',
  });
}
