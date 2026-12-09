// /md/<page>.md: one page of the guide as plain Markdown, for AI tools (linked from each page's head).
import { notFound } from 'next/navigation';
import { markdownParams, pageMarkdown, pageOfMarkdown } from '@/lib/llms';

export const dynamic = 'force-static';
export const dynamicParams = false;

interface Context {
  params: Promise<{ path: string[] }>;
}

export function generateStaticParams(): { path: string[] }[] {
  return markdownParams();
}

export async function GET(_request: Request, { params }: Context): Promise<Response> {
  const page = pageOfMarkdown((await params).path);
  if (!page) notFound();
  return new Response(await pageMarkdown(page), { headers: { 'content-type': 'text/markdown; charset=utf-8' } });
}
