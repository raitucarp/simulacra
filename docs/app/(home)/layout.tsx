import { HomeLayout } from 'fumadocs-ui/layouts/home';
import type { ReactNode } from 'react';
import { SiteFooter } from '@/components/site-footer';
import { baseOptions } from '@/lib/layout.shared';

export default function Layout({ children }: { children: ReactNode }) {
  const { nav, ...options } = baseOptions();
  return (
    <HomeLayout {...options} nav={{ ...nav, transparentMode: 'top' }}>
      {children}
      <SiteFooter />
    </HomeLayout>
  );
}
