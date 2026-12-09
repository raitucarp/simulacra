import './global.css';
import { RootProvider } from 'fumadocs-ui/provider/next';
import type { Metadata, Viewport } from 'next';
import type { ReactNode } from 'react';
import { SystemScript } from '@/components/system-script';
import { basePath } from '@/lib/base-path';
import { absoluteUrl, homeCardPath, siteName, siteOrigin, siteTagline } from '@/lib/site';

const description =
  'A desktop app for your notes and ideas. Write short thoughts, keep the books you read beside them, and let AI thinkers you design answer, question and connect them. For Windows, macOS and Linux.';

// What every page starts with; guide pages and the home page add their own address and card.
export const metadata: Metadata = {
  metadataBase: new URL(siteOrigin),
  title: {
    template: '%s · Simulacra',
    default: siteTagline,
  },
  description,
  applicationName: siteName,
  icons: { icon: `${basePath}/logo.png`, apple: `${basePath}/logo.png` },
  // Large picture previews and full snippets in search results. Indexing is the default, so the
  // 404 page's own "noindex" is the only indexing rule a page carries.
  robots: { 'max-image-preview': 'large', 'max-snippet': -1, 'max-video-preview': -1 },
  // Proves to Google Search Console that this site is the project's own.
  verification: { google: '2_6hQuvSZuAHmbYyZrCjduFD2jrhFmLj8uvMzaUAfzk' },
  openGraph: {
    type: 'website',
    siteName,
    locale: 'en_US',
    title: siteTagline,
    description,
    url: absoluteUrl('/'),
    images: [{ url: absoluteUrl(homeCardPath), width: 1200, height: 630, alt: siteTagline }],
  },
  twitter: {
    card: 'summary_large_image',
    title: siteTagline,
    description,
    images: [absoluteUrl(homeCardPath)],
  },
};

export const viewport: Viewport = {
  themeColor: [
    { media: '(prefers-color-scheme: light)', color: '#fcfcfd' },
    { media: '(prefers-color-scheme: dark)', color: '#0c0c0e' },
  ],
};

export default function Layout({ children }: { children: ReactNode }) {
  return (
    <html lang="en" suppressHydrationWarning>
      <head>
        <SystemScript />
      </head>
      <body className="flex min-h-screen flex-col antialiased">
        <RootProvider
          search={{
            options: { type: 'static', api: `${basePath}/api/search` },
          }}
          theme={{ defaultTheme: 'system', enableSystem: true }}
        >
          {children}
        </RootProvider>
      </body>
    </html>
  );
}
