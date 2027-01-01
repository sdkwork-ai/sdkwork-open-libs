// Generates consumer social-platform defaults from sdkwork-open-libs.
// Source of truth: crates/sdkwork-open-core/src/social.rs
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const sourcePath = path.join(repoRoot, 'crates', 'sdkwork-open-core', 'src', 'social.rs');
const targets = [
  path.resolve(
    repoRoot,
    '..',
    'sdkwork-cloudrouter',
    'apps',
    'sdkwork-cloudrouter-pc',
    'packages',
    'sdkwork-cloudroutes-pc-commons',
    'src',
    'generated',
    'socialPlatformDefaults.generated.ts',
  ),
];

function parsePlatforms(source) {
  const marker = 'pub const SOCIAL_PLATFORM_DEFAULTS: &[SocialPlatformDefault] = &[';
  const start = source.indexOf(marker);
  if (start < 0) throw new Error('SOCIAL_PLATFORM_DEFAULTS not found');
  const end = source.indexOf('];', start);
  const body = source.slice(start, end);
  const re = /SocialPlatformDefault\s*\{\s*code:\s*"([^"]+)",\s*url_placeholder:\s*"([^"]*)",\s*default_enabled:\s*(true|false),\s*default_url:\s*"([^"]*)",?\s*\}/g;
  const platforms = [];
  for (const match of body.matchAll(re)) {
    platforms.push({ code: match[1], urlPlaceholder: match[2], defaultEnabled: match[3] === 'true', defaultUrl: match[4] });
  }
  if (platforms.length === 0) throw new Error('no social platform defaults parsed');
  return platforms;
}

function render(platforms) {
  const lines = [
    '// GENERATED FILE - DO NOT EDIT BY HAND.',
    '//',
    '// Source of truth: sdkwork-open-libs crates/sdkwork-open-core/src/social.rs',
    '//   SOCIAL_PLATFORM_DEFAULTS',
    '//',
    '// Regenerate with: node scripts/generate-social-platform-defaults.mjs --write',
    '// Verify with:     node scripts/generate-social-platform-defaults.mjs --check',
    '',
    'export const SOCIAL_PLATFORM_DEFAULTS = {',
  ];
  for (const platform of platforms) {
    lines.push(`  ${platform.code}: {`);
    lines.push(`    urlPlaceholder: ${JSON.stringify(platform.urlPlaceholder)} as string,`);
    lines.push(`    defaultEnabled: ${platform.defaultEnabled},`);
    lines.push(`    defaultUrl: ${JSON.stringify(platform.defaultUrl)} as string,`);
    lines.push('  },');
  }
  lines.push('} as const;');
  lines.push('');
  return lines.join('\n');
}

const write = process.argv.includes('--write');
const check = process.argv.includes('--check');
if (!write && !check) {
  console.error('usage: node scripts/generate-social-platform-defaults.mjs --write|--check');
  process.exit(2);
}
const platforms = parsePlatforms(readFileSync(sourcePath, 'utf8'));
const content = render(platforms);
let stale = 0;
for (const target of targets) {
  if (check) {
    const current = existsSync(target) ? readFileSync(target, 'utf8') : '';
    if (current !== content) {
      stale += 1;
      console.error(`stale: ${path.relative(repoRoot, target)}`);
    }
  } else {
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, content);
  }
}
if (check && stale > 0) process.exit(1);
console.log(`${check ? 'checked' : 'wrote'} ${targets.length} social platform default catalogs (${platforms.length} platforms)`);