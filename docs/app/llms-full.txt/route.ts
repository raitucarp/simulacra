// /llms-full.txt: every page of the guide as Markdown, in one file.
import { guideText } from '@/lib/llms';

export const dynamic = 'force-static';

export async function GET(): Promise<Response> {
  return new Response(await guideText.full(), { headers: { 'content-type': 'text/plain; charset=utf-8' } });
}
