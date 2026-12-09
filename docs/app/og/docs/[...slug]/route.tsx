// The share card of every guide page, written once while the site is built:
// /og/docs/<slugs>/image.png, with the page's title, description, level and illustration.
import { notFound } from 'next/navigation';
import { renderCard } from '@/lib/card';
import { pageLook } from '@/lib/page-look';
import { source } from '@/lib/source';

export const dynamic = 'force-static';
export const dynamicParams = false;

interface Context {
  params: Promise<{ slug: string[] }>;
}

export function generateStaticParams(): { slug: string[] }[] {
  return source.getPages().map((page) => ({ slug: [...page.slugs, 'image.png'] }));
}

export async function GET(_request: Request, { params }: Context): Promise<Response> {
  const slugs = (await params).slug.slice(0, -1);
  const page = source.getPage(slugs);
  if (!page) notFound();
  const { illustration, level } = pageLook(page);
  const section = slugs.length > 1 ? source.getPage(slugs.slice(0, 1))?.data.title : undefined;
  return renderCard({ title: page.data.title, description: page.data.description, section, level, illustration });
}
