import { DocsLayout } from 'fumadocs-ui/layouts/notebook';
import type { ReactNode } from 'react';
import { baseOptions } from '@/lib/layout.shared';
import { source } from '@/lib/source';

export default function Layout({ children }: { children: ReactNode }) {
  const { nav, ...options } = baseOptions();
  return (
    <DocsLayout
      tree={source.getPageTree()}
      {...options}
      nav={{ ...nav, mode: 'top' }}
      containerProps={{ className: 'sim-docs' }}
    >
      {children}
    </DocsLayout>
  );
}
