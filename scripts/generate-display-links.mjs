// Generates display-only external link metadata for consumer UIs from sdkwork-open-libs.
// Source of truth: crates/sdkwork-open-core/src/external_links.rs
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const sourcePath = path.join(repoRoot, 'crates', 'sdkwork-open-core', 'src', 'external_links.rs');
const targets = [
  path.resolve(repoRoot, '..', 'sdkwork-knowledgebase', 'apps', 'sdkwork-knowledgebase-pc', 'packages', 'sdkwork-knowledgebase-pc-search', 'src', 'generated', 'displayLinks.generated.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-agentstudio', 'apps', 'sdkwork-agentstudio-pc', 'packages', 'sdkwork-agentstudio-pc-ui', 'src', 'generated', 'displayLinks.generated.ts'),
];
const source = readFileSync(sourcePath, 'utf8');
const entries = [...source.matchAll(/pub const ([A-Z0-9_]+): &str =\s*"([^"]+)";/g)].map(([, name, value]) => [name, value]);
if (entries.length === 0) throw new Error('no display link constants found');
const lines = [
  '// GENERATED FILE - DO NOT EDIT BY HAND.',
  '// Source of truth: sdkwork-open-libs crates/sdkwork-open-core/src/external_links.rs.',
  '// Regenerate: node scripts/generate-display-links.mjs --write',
  '// Verify:     node scripts/generate-display-links.mjs --check',
  '',
  'export const DISPLAY_LINKS = {',
];
for (const [name, value] of entries) lines.push(`  ${name}: ${JSON.stringify(value)},`);
lines.push('} as const;', '');
const content = lines.join('\n');
if (argsNeedCheck()) {
  for (const target of targets) {
    if (!existsSync(target) || readFileSync(target, 'utf8') !== content) { console.error(`stale display link catalog: ${target}`); process.exit(1); }
  }
  console.log(`display link catalog is current (${entries.length})`);
} else {
  for (const target of targets) { mkdirSync(path.dirname(target), { recursive: true }); writeFileSync(target, content); }
  console.log(`wrote ${targets.length} display link catalogs (${entries.length})`);
}
function argsNeedCheck() { return process.argv.includes('--check'); }