// Generates storage provider endpoint hints from the open-libs provider catalog.
// Source of truth: crates/sdkwork-open-storage/src/providers.rs
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const providersPath = path.join(repoRoot, 'crates', 'sdkwork-open-storage', 'src', 'providers.rs');
const defaultTargets = [
  path.resolve(
    repoRoot, '..', 'sdkwork-drive', 'apps', 'sdkwork-drive-pc', 'packages',
    'sdkwork-drive-pc-admin-storage-providers', 'src', 'generated',
    'storageProviderEndpoints.ts',
  ),
  path.resolve(
    repoRoot, '..', 'sdkwork-birdcoder2-flutter-mobile', 'services', 'share-worker',
    'scripts', 'generated', 'storageProviderEndpoints.generated.mjs',
  ),
];

function parseDescriptors(source) {
  const re = /pub const ([A-Z0-9_]+): StorageProviderDescriptor = StorageProviderDescriptor \{([\s\S]*?)\n\};/g;
  const out = [];
  for (const match of source.matchAll(re)) {
    const kind = match[2].match(/provider_kind:\s*"([^"]+)"/)?.[1];
    const endpoint = match[2].match(/endpoint_url:\s*"([^"]+)"/)?.[1];
    if (kind && endpoint) out.push([kind, endpoint]);
  }
  if (out.length === 0) throw new Error('no storage provider descriptors found');
  return out;
}

function parseRegionalEndpoints(source) {
  const block = source.match(/pub const STORAGE_REGIONAL_ENDPOINTS[^=]*=\s*&\[([\s\S]*?)\];/)?.[1];
  if (!block) throw new Error('no regional storage endpoints found');
  const out = [];
  for (const match of block.matchAll(/\(\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)"\s*,?\s*\)/g)) {
    out.push([match[1], match[2], match[3]]);
  }
  if (out.length === 0) throw new Error('no regional storage endpoint entries found');
  return out;
}

function renderCatalog(target) {
  const source = readFileSync(providersPath, 'utf8');
  const entries = parseDescriptors(source);
  const regional = parseRegionalEndpoints(source);
  const suffix = target.endsWith('.ts') ? ' as const;' : ';';
  const lines = [
    '// GENERATED FILE - DO NOT EDIT BY HAND.',
    '// Source of truth: sdkwork-open-libs crates/sdkwork-open-storage/src/providers.rs.',
    '// Regenerate: node scripts/generate-storage-provider-endpoints.mjs --write',
    '// Verify:     node scripts/generate-storage-provider-endpoints.mjs --check',
    '',
    'export const STORAGE_PROVIDER_ENDPOINTS = {',
  ];
  for (const [kind, endpoint] of entries) lines.push(`  ${JSON.stringify(kind)}: ${JSON.stringify(endpoint)},`);
  lines.push(`}${suffix}`, '');
  lines.push('export const STORAGE_PROVIDER_REGIONAL_ENDPOINTS = {');
  for (const [kind, region, endpoint] of regional) {
    lines.push(`  ${JSON.stringify(`${kind}:${region}`)}: ${JSON.stringify(endpoint)},`);
  }
  lines.push(`}${suffix}`, '');
  return { content: lines.join('\n'), count: entries.length, regionCount: regional.length };
}

const args = process.argv.slice(2);
const targetIndex = args.indexOf('--target');
const targets = targetIndex >= 0 ? [path.resolve(args[targetIndex + 1])] : defaultTargets;
if (args.includes('--check')) {
  let stale = false;
  for (const target of targets) {
    const { content } = renderCatalog(target);
    if (!existsSync(target) || readFileSync(target, 'utf8') !== content) {
      console.error(`generated catalog is stale: ${target}`);
      stale = true;
    }
  }
  if (stale) process.exit(1);
  const { count, regionCount } = renderCatalog(targets[0]);
  console.log(`storage provider endpoint catalog is current (${count} providers, ${regionCount} regional endpoints)`);
} else {
  for (const target of targets) {
    const { content, count, regionCount } = renderCatalog(target);
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, content);
    console.log(`wrote ${target} (${count} providers, ${regionCount} regional endpoints)`);
  }
}
