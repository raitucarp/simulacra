// Checks that every file the site offers for download answers: the files of the release the build
// links to, the checksum list, and every release link written by hand in a page or component.
// Usage: node scripts/check-downloads.mjs      Skipped, with a message, when GitHub cannot be reached.
import { readFileSync } from 'node:fs';
import { join, relative, sep } from 'node:path';
import { resolveRelease } from '../lib/downloads.ts';
import { plural, root, walk } from './check-shared.mjs';

const attempts = 3;
const timeoutMs = 15_000;

/** The status and size a HEAD request gets, retried while the server or the network fails. */
async function head(url) {
  let failure = '';
  for (let attempt = 1; attempt <= attempts; attempt++) {
    try {
      const response = await fetch(url, { method: 'HEAD', redirect: 'follow', signal: AbortSignal.timeout(timeoutMs) });
      if (response.ok) return { ok: true, bytes: Number(response.headers.get('content-length')) };
      failure = `answered ${response.status}`;
      if (response.status === 404 || response.status === 410) break;
    } catch (error) {
      failure = error.cause?.code ?? error.name;
    }
    if (attempt < attempts) await new Promise((resolve) => setTimeout(resolve, 1000 * attempt));
  }
  return { ok: false, failure };
}

async function online() {
  try {
    await fetch('https://github.com', { method: 'HEAD', redirect: 'manual', signal: AbortSignal.timeout(timeoutMs) });
    return true;
  } catch {
    return false;
  }
}

if (!(await online())) {
  console.log('Downloads skipped: github.com cannot be reached from here, so no link was checked.');
} else {
  const release = await resolveRelease();
  const targets = new Map(release.files.map((file) => [file.url, { where: file.key, bytes: file.bytes }]));
  targets.set(release.checksumsUrl, { where: 'checksum list' });
  for (const file of ['content', 'app', 'components'].flatMap((folder) => walk(join(root, folder)))) {
    if (!/\.(mdx|tsx?)$/.test(file)) continue;
    for (const [url] of readFileSync(file, 'utf8').matchAll(/https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/releases\/(?:latest\/)?download\/[^\s)"'`<>]+/g)) {
      if (!targets.has(url)) targets.set(url, { where: relative(root, file).split(sep).join('/') });
    }
  }

  const results = await Promise.all(
    [...targets].map(async ([url, target]) => ({ url, ...target, ...(await head(url)) })),
  );
  let problems = 0;
  for (const result of results) {
    if (result.ok) continue;
    console.error(`✗ ${result.where}: ${result.url} ${result.failure}`);
    problems++;
  }
  for (const file of release.files) {
    const answer = results.find((result) => result.url === file.url);
    if (answer?.ok && answer.bytes && answer.bytes !== file.bytes) {
      console.error(`✗ ${file.key}: ${file.name} has ${answer.bytes} bytes, the site says ${file.bytes}`);
      problems++;
    }
  }
  const from = release.from === 'github' ? 'newest release' : 'pinned release';
  if (problems) {
    console.error(`${plural(problems, 'download problem')} (${from} ${release.tag})`);
    process.exitCode = 1;
  } else console.log(`Downloads OK (${plural(results.length, 'link')}, ${from} ${release.tag})`);
}
