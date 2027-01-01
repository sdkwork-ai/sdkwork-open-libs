// Generates storage provider endpoint hints from the open-libs provider catalog.
// Source of truth: crates/sdkwork-open-storage/src/providers.rs
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const providersPath = path.join(repoRoot, 'crates', 'sdkwork-open-storage', 'src', 'providers.rs');
const defaultTarget = path.resolve(
  repoRoot, '..', 'sdkwork-drive', 'apps', 'sdkwork-drive-pc', 'packages',
  'sdkwork-drive-pc-admin-storage-providers', 'src', 'generated',
  'storageProviderEndpoints.ts',
);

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

function renderCatalog() {
  const entries = parseDescriptors(readFileSync(providersPath, 'utf8'));
  const lines = [
    '// GENERATED FILE - DO NOT EDIT BY HAND.',
    '// Source of truth: sdkwork-open-libs crates/sdkwork-open-storage/src/providers.rs.',
    '// Regenerate: node scripts/generate-storage-provider-endpoints.mjs --write',
    '// Verify:     node scripts/generate-storage-provider-endpoints.mjs --check',
    '',
    'export const STORAGE_PROVIDER_ENDPOINTS = {',
  ];
  for (const [kind, endpoint] of entries) lines.push(`  ${JSON.stringify(kind)}: ${JSON.stringify(endpoint)},`);
  lines.push('} as const;', '');
  return { content: lines.join('\n'), count: entries.length };
}

const args = process.argv.slice(2);
const targetIndex = args.indexOf('--target');
const target = targetIndex >= 0 ? path.resolve(args[targetIndex + 1]) : defaultTarget;
const { content, count } = renderCatalog();
if (args.includes('--check')) {
  if (readFileSync(target, 'utf8') !== content) {
    console.error(`generated catalog is stale: ${target}`);
    process.exit(1);
  }
  console.log(`storage provider endpoint catalog is current (${count})`);
} else {
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, content);
  console.log(`wrote ${target} (${count})`);
}
