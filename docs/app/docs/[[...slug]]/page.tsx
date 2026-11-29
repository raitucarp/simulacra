import { Lightbox } from 'fumadocs-ui/components/image-zoom';
import { DocsBody, DocsPage } from 'fumadocs-ui/layouts/notebook/page';
import { createRelativeLink } from 'fumadocs-ui/mdx';
import type { Metadata } from 'next';
import { notFound } from 'next/navigation';
import { PageEnd, PageHeader } from '@/components/page-parts';
import { pageLook } from '@/lib/page-look';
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

  return (
    <DocsPage
      key={page.url}
      className="sim-page"
      toc={page.data.toc}
      full={page.data.full}
      tableOfContent={{ style: 'clerk' }}
      footer={{ enabled: false }}
    >
      <PageHeader title={page.data.title} description={page.data.description} {...pageLook(page)} />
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
  return { title: page.data.title, description: page.data.description };
}
