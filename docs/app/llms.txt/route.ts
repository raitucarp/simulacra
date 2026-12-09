// /llms.txt: what the site is, then every page of the guide with a link to its Markdown copy.
import { guideText } from '@/lib/llms';
import { absoluteUrl } from '@/lib/site';

export const dynamic = 'force-static';

const intro = `# Simulacra

> Simulacra is a free desktop app for Windows, macOS and Linux: a second brain on your own computer. You write short thoughts, keep the books you read beside them, and AI thinkers you design answer, question and connect them. Everything stays in one file on your computer.

This is the user guide, written for people who use the app. Download: ${absoluteUrl('/docs/getting-started/')}. Every page in one file: ${absoluteUrl('/llms-full.txt')}.
`;

export async function GET(): Promise<Response> {
  // The library's index starts with its own title line; the intro above replaces it.
  const index = (await guideText.index()).replace(/^# .*\n+/, '');
  return new Response(`${intro}\n${index}`, { headers: { 'content-type': 'text/plain; charset=utf-8' } });
}
