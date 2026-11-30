import { ArrowDownToLine, Laptop, Monitor, SquareTerminal } from 'lucide-react';
import Link from 'next/link';
import type { ReactNode } from 'react';
import { basePath } from '@/lib/base-path';
import {
  fileOf,
  fileSpecs,
  getRelease,
  mainFile,
  megabytes,
  specOf,
  systems,
  type System,
} from '@/lib/downloads';
import { CopyButton } from './copy-button';
import { TableScroll } from './table-scroll';

/** The page that says how to get and install the app. */
export const installPage = '/docs/getting-started';

const systemIcons: Record<System, ReactNode> = {
  windows: <Monitor aria-hidden />,
  macos: <Laptop aria-hidden />,
  linux: <SquareTerminal aria-hidden />,
};

/** Shows its children only on the given systems (see `SystemScript`). */
function OnSystem({ system, children }: { system: System | 'phone'; children: ReactNode }) {
  return <div data-os-show={system}>{children}</div>;
}

/** Hides its children on the system they are already offered for by the big button. */
function OffSystem({ system, children }: { system?: System; children: ReactNode }) {
  return system ? <div data-os-hide={system}>{children}</div> : children;
}

/**
 * The big download button: the visitor's own system first, every other file below it. The links
 * are the files themselves. On a phone it explains that this is a desktop app and copies the link.
 */
export function Download({ align = 'start', id }: { align?: 'start' | 'center'; id?: string }) {
  const release = getRelease();
  const centred = align === 'center';
  return (
    <div id={id} className={`not-prose my-6 flex scroll-mt-24 flex-col gap-3 ${centred ? 'items-center text-center' : 'items-start'}`}>
      {systems.map(({ key, name }) => {
        const file = fileOf(release, mainFile[key]);
        const spec = specOf(mainFile[key]);
        return (
          <OnSystem key={key} system={key}>
            <a href={file.url} className="sim-btn sim-btn-lg">
              <ArrowDownToLine aria-hidden className="size-6 shrink-0" />
              <span className="flex flex-col items-start leading-tight">
                <span className="text-[1.05rem] font-semibold">Download for {name}</span>
                <span className="text-xs opacity-90">
                  {key === 'macos' ? 'Apple silicon' : spec.kind} · version {release.version} · {megabytes(file.bytes)}
                </span>
              </span>
            </a>
          </OnSystem>
        );
      })}
      <OnSystem system="phone">
        <div className="sim-glass flex w-full max-w-md flex-col gap-3 rounded-2xl p-4 text-start">
          <p className="m-0 text-sm">
            <strong className="font-semibold">Simulacra runs on a computer</strong>, with Windows, macOS or Linux. Copy
            the link and open it there.
          </p>
          <CopyButton value={`${basePath}${installPage}/`} label="Copy the link" className="sim-btn justify-center" />
        </div>
      </OnSystem>

      <div className={`flex flex-wrap gap-2 ${centred ? 'justify-center' : ''}`}>
        {fileSpecs.map((spec) => (
          <OffSystem key={spec.key} system={systems.find(({ key }) => mainFile[key] === spec.key)?.key}>
            <a href={fileOf(release, spec.key).url} className="sim-chip">
              {systemIcons[spec.system]}
              {spec.short}
            </a>
          </OffSystem>
        ))}
      </div>
    </div>
  );
}

/** A small button for the header and the ends of pages. On a phone it opens the install page. */
export function CompactDownload({ className = '' }: { className?: string }) {
  const release = getRelease();
  const look = `sim-btn sim-btn-sm ${className}`;
  return (
    <>
      {systems.map(({ key, name }) => (
        <OnSystem key={key} system={key}>
          <a href={fileOf(release, mainFile[key]).url} className={look} title={`Download Simulacra ${release.version} for ${name}`}>
            <ArrowDownToLine aria-hidden className="size-4" />
            Download
          </a>
        </OnSystem>
      ))}
      <OnSystem system="phone">
        <Link href={installPage} className={look}>
          <ArrowDownToLine aria-hidden className="size-4" />
          Get the app
        </Link>
      </OnSystem>
    </>
  );
}

/** Every file, what it is for, how to install it and how to check it arrived whole. */
export function DownloadTable() {
  const release = getRelease();
  return (
    <div className="my-6">
      <TableScroll>
        <thead>
          <tr>
            <th>System</th>
            <th>File</th>
            <th>Size</th>
            <th>How to install</th>
            <th>Fingerprint (SHA-256)</th>
          </tr>
        </thead>
        <tbody>
          {fileSpecs.map((spec) => {
            const file = fileOf(release, spec.key);
            return (
              <tr key={spec.key}>
                <th scope="row">{spec.title}</th>
                <td className="min-w-40">
                  <a href={file.url} className="sim-chip not-prose">
                    <ArrowDownToLine aria-hidden />
                    {spec.kind}
                  </a>
                  <span className="mt-1 block text-xs text-fd-muted-foreground [overflow-wrap:anywhere]">{file.name}</span>
                </td>
                <td className="whitespace-nowrap">{megabytes(file.bytes)}</td>
                <td className="min-w-60">{spec.install(file.name).join(' ')}</td>
                <td className="min-w-56">
                  <span className="flex items-start gap-1.5">
                    <code className="text-[11px]! leading-snug [overflow-wrap:anywhere]">{file.sha256}</code>
                    <CopyButton
                      value={file.sha256}
                      label={`Copy the fingerprint of ${file.name}`}
                      hideLabel
                      className="rounded-md p-1.5 text-fd-muted-foreground transition-colors hover:bg-fd-accent hover:text-fd-foreground"
                    />
                  </span>
                </td>
              </tr>
            );
          })}
        </tbody>
      </TableScroll>
      <p className="text-sm text-fd-muted-foreground">
        These are the files of version {release.version}, released on {release.date}. The fingerprint is a long code
        worked out from every byte of a file. If your copy gives the same code, it arrived whole and nobody changed it.
        Checking is optional: on Windows, type <code>certutil -hashfile</code>, a space, the file’s name and{' '}
        <code>SHA256</code> in a terminal; on a Mac, type <code>shasum -a 256</code> and the file’s name; on Linux, type{' '}
        <code>sha256sum</code> and the file’s name. All the codes are also in{' '}
        <a href={release.checksumsUrl}>one list</a>.
      </p>
    </div>
  );
}

/** A wide closing band with the download button, for the ends of important pages. */
export function DownloadBand({ title, children, art }: { title: string; children?: ReactNode; art?: ReactNode }) {
  return (
    <section className="sim-band not-prose">
      <div className="relative z-10 flex flex-col items-center gap-2 text-center">
        {art}
        <h2 className="m-0 text-2xl font-semibold tracking-tight text-balance md:text-3xl">{title}</h2>
        {children ? <div className="max-w-xl text-fd-muted-foreground">{children}</div> : null}
        <Download align="center" />
      </div>
    </section>
  );
}
