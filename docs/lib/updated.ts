// When each guide page last changed, read from git once before the build (like the release in
// downloads.ts), so the sitemap, the "Updated" line and structured data agree on every page.
// Only Node built-ins are imported, so next.config.mjs and the check scripts can read it too.
import { execFileSync } from 'node:child_process';

/** The variable next.config.mjs hands the dates to every build worker in. */
export const updatedVariable = 'SIMULACRA_UPDATED';

/** The folder of the guide pages, from the docs folder. */
const contentDir = 'content/docs';

/**
 * File (relative to `content/docs`) → the ISO date of the last commit that changed it. Empty when
 * git is missing or the checkout has no history; pages then go without a date rather than a wrong one.
 */
export function resolveUpdated(cwd = process.cwd()): Record<string, string> {
  let log: string;
  try {
    log = execFileSync('git', ['log', '--relative', '--format=%x00%cI', '--name-only', '--', contentDir], {
      cwd,
      encoding: 'utf8',
      maxBuffer: 64 * 1024 * 1024,
    });
  } catch (error) {
    console.warn(`[updated] git log failed (${error instanceof Error ? error.message : error}); pages go undated.`);
    return {};
  }
  const found: Record<string, string> = {};
  for (const commit of log.split('\0').slice(1)) {
    const [date, ...files] = commit.split('\n').map((line) => line.trim());
    for (const file of files) {
      if (!file.startsWith(`${contentDir}/`)) continue;
      // The log is newest first: the first date a file is seen with is its last change.
      found[file.slice(contentDir.length + 1)] ??= date;
    }
  }
  return found;
}

let cache: Record<string, string> | undefined;

/** The dates next.config.mjs resolved, read once per worker. */
function dates(): Record<string, string> {
  cache ??= JSON.parse(process.env[updatedVariable] ?? '{}') as Record<string, string>;
  return cache;
}

/** The ISO date a guide page (its path in `content/docs`) last changed, if git knows it. */
export function updatedOf(file: string): string | undefined {
  return dates()[file.split('\\').join('/')];
}

/** The newest change of any guide page. */
export function lastUpdated(): string | undefined {
  const all = Object.values(dates());
  return all.length ? all.reduce((a, b) => (Date.parse(a) > Date.parse(b) ? a : b)) : undefined;
}
