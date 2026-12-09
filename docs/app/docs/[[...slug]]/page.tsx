import { Lightbox } from 'fumadocs-ui/components/image-zoom';
import { DocsBody, DocsPage } from 'fumadocs-ui/layouts/notebook/page';
import { createRelativeLink } from 'fumadocs-ui/mdx';
import type { Metadata } from 'next';
import { notFound } from 'next/navigation';
import { JsonLd } from '@/components/json-ld';
import { PageEnd, PageHeader } from '@/components/page-parts';
import { pageLook } from '@/lib/page-look';
import { absoluteUrl, cardPath, markdownPath, pageUrl, siteName } from '@/lib/site';
import { pageSchema } from '@/lib/structured-data';
import { documentTitle } from '@/lib/titles';
import { updatedOf } from '@/lib/updated';
import { source } from '@/lib/source';
import { getMDXComponents } from '@/mdx-components';

interface PageProps {
  params: Promise<{ slug?: string[] }>;
}

export default async function Page(props: PageProps) {
  const params = await props.params;
  const page = source.getPage(params.slug);
  if (!page) notFound();

  const MDX = page.data.body;
  const updated = updatedOf(page.path);

  return (
    <DocsPage
      key={page.url}
      className="sim-page"
      toc={page.data.toc}
      full={page.data.full}
      tableOfContent={{ style: 'clerk' }}
      footer={{ enabled: false }}
    >
      <JsonLd data={pageSchema(page, updated)} />
      <PageHeader title={page.data.title} description={page.data.description} updated={updated} {...pageLook(page)} />
      <DocsBody>
        <Lightbox>
          <MDX components={getMDXComponents({ a: createRelativeLink(source, page) })} />
        </Lightbox>
      </DocsBody>
      <PageEnd url={page.url} />
    </DocsPage>
  );
}

export function generateStaticParams() {
  return source.generateParams();
}

export async function generateMetadata(props: PageProps): Promise<Metadata> {
  const params = await props.params;
  const page = source.getPage(params.slug);
  if (!page) notFound();
  const { description } = page.data;
  const title = documentTitle(page);
  const url = pageUrl(page.url);
  const card = { url: absoluteUrl(cardPath(page.slugs)), width: 1200, height: 630, alt: title };
  return {
    title,
    description,
    alternates: {
      canonical: url,
      // The same page as plain Markdown, for AI tools.
      types: { 'text/markdown': absoluteUrl(markdownPath(page.slugs)) },
    },
    openGraph: {
      type: 'article',
      siteName,
      locale: 'en_US',
      url,
      title,
      description,
      images: [card],
      modifiedTime: updatedOf(page.path),
    },
    twitter: { card: 'summary_large_image', title, description, images: [card.url] },
  };
}
