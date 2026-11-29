import './global.css';
import { RootProvider } from 'fumadocs-ui/provider/next';
import type { Metadata, Viewport } from 'next';
import type { ReactNode } from 'react';
import { SystemScript } from '@/components/system-script';
import { basePath } from '@/lib/base-path';

export const metadata: Metadata = {
  title: {
    template: '%s · Simulacra',
    default: 'Simulacra: a second brain on your own computer',
  },
  description:
    'A desktop app for your notes and ideas. Write short thoughts, keep the books you read beside them, and let AI thinkers you design answer, question and connect them. For Windows, macOS and Linux.',
  icons: { icon: `${basePath}/logo.png` },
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
