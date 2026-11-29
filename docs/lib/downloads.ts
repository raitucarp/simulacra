// The downloads the site offers: which files exist, what each one is for, and where the newest
// release keeps them. Plain TypeScript without imports, so Next.js, next.config.mjs and
// scripts/check-downloads.mjs all read this one module (Node strips the types itself).

export const repository = 'raitucarp/simulacra';

export type System = 'windows' | 'macos' | 'linux';

export type FileKey =
  | 'windows-setup'
  | 'windows-zip'
  | 'mac-apple'
  | 'mac-intel'
  | 'linux-appimage'
  | 'linux-deb'
  | 'linux-archive';

/** One kind of file, the same in every release. */
export interface FileSpec {
  key: FileKey;
  system: System;
  /** The computer it is for, as a visitor would say it. */
  title: string;
  /** A few words for buttons. */
  short: string;
  /** What kind of file it is. */
  kind: string;
  /** The name without a version (releases from 0.3 on). */
  stableName: string;
  /** The name with the version, which every release has. */
  versionedName: (version: string) => string;
  /** How to install it, in two plain sentences. */
  install: (fileName: string) => [string, string];
}

/** A file of one release, ready to link to. */
export interface DownloadFile {
  key: FileKey;
  name: string;
  url: string;
  bytes: number;
  sha256: string;
}

export interface Release {
  tag: string;
  version: string;
  /** Release day, `YYYY-MM-DD`. */
  date: string;
  /** `github` when read from GitHub during the build, `pinned` when that was not possible. */
  from: 'github' | 'pinned';
  checksumsUrl: string;
  files: DownloadFile[];
}

/** Every file the site offers, in the order it lists them. */
export const fileSpecs: FileSpec[] = [
  {
    key: 'windows-setup',
    system: 'windows',
    title: 'Windows 10 or 11',
    short: 'Windows',
    kind: 'Installer',
    stableName: 'Simulacra-Windows-x64-Setup.exe',
    versionedName: (v) => `simulacra_${v}_x64-setup.exe`,
    install: () => [
      'Double-click the file and follow the steps.',
      'If Windows asks whether to trust it, choose “More info”, then “Run anyway”.',
    ],
  },
  {
    key: 'windows-zip',
    system: 'windows',
    title: 'Windows, without installing',
    short: 'Windows (zip)',
    kind: 'Zip folder',
    stableName: 'Simulacra-Windows-x64.zip',
    versionedName: (v) => `simulacra-${v}-windows-x64.zip`,
    install: () => [
      'Right-click the file and choose “Extract All”.',
      'Open the new folder and double-click simulacra.exe.',
    ],
  },
  {
    key: 'mac-apple',
    system: 'macos',
    title: 'Mac with Apple silicon',
    short: 'Mac (Apple silicon)',
    kind: 'Disk image',
    stableName: 'Simulacra-macOS-AppleSilicon.dmg',
    versionedName: (v) => `Simulacra_${v}_aarch64.dmg`,
    install: () => [
      'Open the file and drag Simulacra to Applications.',
      'The first time, right-click Simulacra there, choose “Open”, then confirm.',
    ],
  },
  {
    key: 'mac-intel',
    system: 'macos',
    title: 'Mac with an Intel chip',
    short: 'Mac (Intel)',
    kind: 'Disk image',
    stableName: 'Simulacra-macOS-Intel.dmg',
    versionedName: (v) => `Simulacra_${v}_x64.dmg`,
    install: () => [
      'Open the file and drag Simulacra to Applications.',
      'The first time, right-click Simulacra there, choose “Open”, then confirm.',
    ],
  },
  {
    key: 'linux-appimage',
    system: 'linux',
    title: 'Linux, any kind',
    short: 'Linux (AppImage)',
    kind: 'AppImage',
    stableName: 'Simulacra-Linux-x64.AppImage',
    versionedName: (v) => `simulacra_${v}_x86_64.AppImage`,
    install: () => [
      'Right-click the file, open its properties and allow it to run as a program.',
      'Then double-click it: there is nothing to install.',
    ],
  },
  {
    key: 'linux-deb',
    system: 'linux',
    title: 'Linux: Debian and Ubuntu',
    short: 'Linux (.deb)',
    kind: 'Package',
    stableName: 'Simulacra-Linux-x64.deb',
    versionedName: (v) => `simulacra_${v}_amd64.deb`,
    install: (name) => [
      `Open a terminal in the folder you saved it to and type “sudo apt install ./${name}”.`,
      'It brings in the few parts it needs by itself.',
    ],
  },
  {
    key: 'linux-archive',
    system: 'linux',
    title: 'Linux, without installing',
    short: 'Linux (archive)',
    kind: 'Archive',
    stableName: 'Simulacra-Linux-x64.tar.gz',
    versionedName: (v) => `simulacra-${v}-linux-x64.tar.gz`,
    install: () => ['Extract the file and open the new folder.', 'Start the program called simulacra.'],
  },
];

/** The file the big button offers on each system. */
export const mainFile: Record<System, FileKey> = {
  windows: 'windows-setup',
  macos: 'mac-apple',
  linux: 'linux-appimage',
};

export const systems: { key: System; name: string }[] = [
  { key: 'windows', name: 'Windows' },
  { key: 'macos', name: 'Mac' },
  { key: 'linux', name: 'Linux' },
];

export function specOf(key: FileKey): FileSpec {
  const spec = fileSpecs.find((one) => one.key === key);
  if (!spec) throw new Error(`unknown download: ${key}`);
  return spec;
}

export function fileOf(release: Release, key: FileKey): DownloadFile {
  const file = release.files.find((one) => one.key === key);
  if (!file) throw new Error(`release ${release.tag} has no ${key}`);
  return file;
}

/** A size as a visitor reads it: `15 MB`. */
export function megabytes(bytes: number): string {
  return `${Math.round(bytes / 1_000_000)} MB`;
}

function assetUrl(tag: string, name: string): string {
  return `https://github.com/${repository}/releases/download/${tag}/${name}`;
}

// The files of v0.2.0 exactly as published, used when GitHub cannot be asked during a build.
const pinnedVersion = '0.2.0';
const pinnedFacts: Record<FileKey, [bytes: number, sha256: string]> = {
  'windows-setup': [14954602, '2f324ac37f53d0cadbde28bdec2fa2e6b52a804f4ed2f788d2ad87108e5cdf17'],
  'windows-zip': [20244093, '75333168534409d2993492ac9984d709f66e6b960351d886a6604e2d3a4c5946'],
  'mac-apple': [19524152, '159a7faff0c1567ca0d539622e04969effeffc2f3670d02ac98e0ee552905498'],
  'mac-intel': [21023022, 'e9bb8d66b287fd4cf08fc9a9b918e0a885221b6387b63515ab9c840f823125c2'],
  'linux-appimage': [26384888, '183cb5841147fc8185b5e67fbe3130583c136eb80a1dcf60f89e46f21ca2fcf0'],
  'linux-deb': [27641702, '45561b427f66baab32cd5b0a1278b16e8144ed860ed531040098806a8f3418cd'],
  'linux-archive': [27623971, 'b382ca7a1bbcc341baab60af2f17bad895618c10696532549f5ebedb2f1a5779'],
};

export const pinnedRelease: Release = {
  tag: `v${pinnedVersion}`,
  version: pinnedVersion,
  date: '2026-11-25',
  from: 'pinned',
  checksumsUrl: assetUrl(`v${pinnedVersion}`, 'SHA256SUMS.txt'),
  files: fileSpecs.map((spec) => {
    const [bytes, sha256] = pinnedFacts[spec.key];
    const name = spec.versionedName(pinnedVersion);
    return { key: spec.key, name, url: assetUrl(`v${pinnedVersion}`, name), bytes, sha256 };
  }),
};

interface GitHubAsset {
  name: string;
  size: number;
  digest?: string | null;
}

interface GitHubRelease {
  tag_name: string;
  published_at: string;
  assets: GitHubAsset[];
}

/** The release GitHub describes, or the reason it cannot be offered. */
function fromGitHub(data: GitHubRelease): Release | string {
  const tag = data.tag_name;
  const version = tag.replace(/^v/, '');
  if (!/^v\d+\.\d+\.\d+/.test(tag)) return `unexpected tag ${tag}`;
  const files: DownloadFile[] = [];
  for (const spec of fileSpecs) {
    const wanted = [spec.stableName, spec.versionedName(version)];
    const asset = wanted.map((name) => data.assets.find((one) => one.name === name)).find(Boolean);
    const sha256 = asset?.digest?.match(/^sha256:([0-9a-f]{64})$/)?.[1];
    if (!asset || !sha256) return `${tag} has no ${wanted.join(' or ')} with a checksum`;
    files.push({ key: spec.key, name: asset.name, url: assetUrl(tag, asset.name), bytes: asset.size, sha256 });
  }
  return {
    tag,
    version,
    date: data.published_at.slice(0, 10),
    from: 'github',
    checksumsUrl: assetUrl(tag, 'SHA256SUMS.txt'),
    files,
  };
}

/** Asks GitHub for the newest release; the pinned one when it does not answer in time. */
export async function resolveRelease(timeoutMs = 5000): Promise<Release> {
  const token = process.env.GITHUB_TOKEN;
  let reason: string;
  try {
    const response = await fetch(`https://api.github.com/repos/${repository}/releases/latest`, {
      headers: {
        accept: 'application/vnd.github+json',
        'user-agent': 'docs-build',
        ...(token ? { authorization: `Bearer ${token}` } : {}),
      },
      signal: AbortSignal.timeout(timeoutMs),
    });
    if (!response.ok) reason = `GitHub answered ${response.status}`;
    else {
      const release = fromGitHub((await response.json()) as GitHubRelease);
      if (typeof release !== 'string') return release;
      reason = release;
    }
  } catch (error) {
    reason = error instanceof Error ? error.message : String(error);
  }
  console.warn(`[downloads] ${reason}; offering the pinned ${pinnedRelease.tag} instead.`);
  return pinnedRelease;
}

/** The variable next.config.mjs hands the resolved release to every build worker in. */
export const releaseVariable = 'SIMULACRA_RELEASE';

/** The release of this build: asked for once, the same on every page. */
export function getRelease(): Release {
  const resolved = process.env[releaseVariable];
  return resolved ? (JSON.parse(resolved) as Release) : pinnedRelease;
}
