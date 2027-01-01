// Generates provider base URL metadata for consumer frontends from sdkwork-open-libs.
// Source of truth: sdkwork-open-github / sdkwork-open-core social metadata.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const sources = [
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-github', 'src', 'lib.rs'),
    constants: [['API_BASE', 'GITHUB_API_BASE'], ['WEB_BASE', 'GITHUB_WEB_BASE']],
  },
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-core', 'src', 'social.rs'),
    constants: [['X_PROFILE_BASE_URL', 'X_PROFILE_BASE']],
  },
];
const targets = [
  path.resolve(repoRoot, '..', 'sdkwork-dsh-harness-remote', 'packages', 'app-core', 'src', 'providerBaseUrls.generated.ts'),
];

function parseConstant(source, name) {
  const re = new RegExp(`pub const ${name}: &str =\\s*"([^"]+)";`);
  const match = source.match(re);
  if (!match) throw new Error(`constant ${name} not found`);
  return match[1];
}

function render() {
  const entries = [];
  for (const source of sources) {
    const text = readFileSync(source.path, 'utf8');
    for (const [sourceName, outputName] of source.constants) entries.push([outputName, parseConstant(text, sourceName)]);
  }
  const lines = [
    '// GENERATED FILE - DO NOT EDIT BY HAND.',
    '// Source of truth: sdkwork-open-libs provider metadata.',
    '// Regenerate: node scripts/generate-provider-base-urls.mjs --write',
    '// Verify:     node scripts/generate-provider-base-urls.mjs --check',
    '',
    'export const PROVIDER_BASE_URLS = {',
  ];
  for (const [name, value] of entries) lines.push(`  ${name}: ${JSON.stringify(value)},`);
  lines.push('} as const;', '');
  return { content: lines.join('\n'), count: entries.length };
}

const args = process.argv.slice(2);
const { content, count } = render();
if (args.includes('--check')) {
  for (const target of targets) {
    if (!existsSync(target) || readFileSync(target, 'utf8') !== content) {
      console.error(`stale provider base URL catalog: ${target}`);
      process.exit(1);
    }
  }
  console.log(`provider base URL catalog is current (${count})`);
} else if (args.includes('--write')) {
  for (const target of targets) {
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, content);
  }
  console.log(`wrote ${targets.length} provider base URL catalogs (${count})`);
} else {
  console.error('usage: node scripts/generate-provider-base-urls.mjs --write|--check');
  process.exit(2);
}