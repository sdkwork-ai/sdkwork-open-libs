// Generates provider base URL metadata for consumer frontends from sdkwork-open-libs.
// Source of truth: sdkwork-open-github / sdkwork-open-google / sdkwork-open-core / sdkwork-open-model metadata.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const sources = [
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-github', 'src', 'lib.rs'),
    constants: [
      ['API_BASE', 'GITHUB_API_BASE'],
      ['WEB_BASE', 'GITHUB_WEB_BASE'],
      ['LOGIN_URL', 'GITHUB_LOGIN_URL'],
      ['DEVICE_LOGIN_URL', 'GITHUB_DEVICE_LOGIN_URL'],
      ['AUTHORIZE_URL', 'GITHUB_OAUTH_AUTHORIZE_URL'],
      ['TOKEN_URL', 'GITHUB_OAUTH_TOKEN_URL'],
    ],
  },
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-github', 'src', 'import.rs'),
    constants: [['RAW_SOURCE_BASE', 'GITHUB_RAW_SOURCE_BASE']],
  },
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-google', 'src', 'oauth.rs'),
    constants: [
      ['GOOGLE_AUTHORIZE_URL', 'GOOGLE_AUTHORIZE_URL'],
      ['GOOGLE_ACCOUNTS_ORIGIN', 'GOOGLE_ACCOUNTS_ORIGIN'],
      ['GOOGLE_TOKEN_URL', 'GOOGLE_TOKEN_URL'],
      ['GOOGLE_REVOKE_URL', 'GOOGLE_REVOKE_URL'],
      ['GOOGLE_USERINFO_URL', 'GOOGLE_USERINFO_URL'],
    ],
  },
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-core', 'src', 'social.rs'),
    constants: [
      ['X_PROFILE_BASE_URL', 'X_PROFILE_BASE'],
      ['FACEBOOK_PROFILE_BASE_URL', 'FACEBOOK_PROFILE_BASE'],
      ['X_API_ORIGIN', 'X_API'],
      ['DOUYIN_OPEN_API_ORIGIN', 'DOUYIN_OPEN_API'],
    ],
  },
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-meta', 'src', 'config.rs'),
    constants: [['DEFAULT_GRAPH_BASE', 'META_GRAPH_BASE']],
  },
  {
    path: path.join(repoRoot, 'crates', 'sdkwork-open-model', 'src', 'model_gateway.rs'),
    constants: [
      ['QWEN_CODE_ASSETS_BASE_URL', 'QWEN_CODE_ASSETS_BASE'],
      ['DASHSCOPE_API_ORIGIN', 'DASHSCOPE_API_ORIGIN'],
      ['VOLCENGINE_ARK_ORIGIN', 'VOLCENGINE_ARK_ORIGIN'],
    ],
  },
];
const targets = [
  { path: path.resolve(repoRoot, '..', 'sdkwork-dsh-harness-remote', 'packages', 'app-core', 'src', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-OpenMausBot', 'shared', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-OpenMausBot', 'shared', 'providerBaseUrls.generated.mjs'), language: 'js' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2-portal', 'apps', 'sdkwork-birdcoder2-portal-pc', 'packages', 'sdkwork-birdcoder2-portal-pc-core', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2-portal', 'apps', 'sdkwork-birdcoder2-portal-pc', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2-flutter-mobile', 'services', 'share-worker', 'src', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2-flutter-mobile', 'site', 'share', 'providerBaseUrls.generated.js'), language: 'browser' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2-flutter-mobile', 'app', 'lib', 'generated', 'provider_endpoints.dart'), language: 'dart' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'client', 'ui-sdkwork-markets', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'apps', 'plugin-market-generator', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'apps', 'desktop-publisher', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'interaction', 'tool-sdkwork-knowledge', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'scripts', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'scripts', 'generated', 'providerBaseUrls.generated.mjs'), language: 'js' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'client', 'ui-sdkwork-markets', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'apps', 'plugin-market-generator', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'apps', 'desktop-publisher', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'interaction', 'tool-sdkwork-knowledge', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'scripts', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'scripts', 'generated', 'providerBaseUrls.generated.mjs'), language: 'js' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-xiaozhi-esp32', 'scripts', 'generated', 'provider_base_urls.py'), language: 'python' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-video-cut', 'scripts', 'generated', 'providerBaseUrls.generated.mjs'), language: 'js' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'boot', 'plugin-market', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'boot', 'plugin-market', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
  { path: path.resolve(repoRoot, '..', 'sdkwork-codebox', 'apps', 'sdkwork-codebox-pc', 'packages', 'sdkwork-codebox-types', 'src', 'generated', 'providerBaseUrls.generated.ts'), language: 'ts' },
];

function parseConstant(source, name) {
  const re = new RegExp(`pub const ${name}: &str =\\s*"([^"]+)";`);
  const match = source.match(re);
  if (!match) throw new Error(`constant ${name} not found`);
  return match[1];
}

function entries() {
  const result = [];
  for (const source of sources) {
    const text = readFileSync(source.path, 'utf8');
    for (const [sourceName, outputName] of source.constants) result.push([outputName, parseConstant(text, sourceName)]);
  }
  return result;
}

function lowerCamel(name) {
  const parts = name.toLowerCase().split('_');
  return parts[0] + parts.slice(1).map((part) => part.charAt(0).toUpperCase() + part.slice(1)).join('');
}

function render(items, language) {
  const header = [
    '// GENERATED FILE - DO NOT EDIT BY HAND.',
    '// Source of truth: sdkwork-open-libs provider metadata.',
    '// Regenerate: node scripts/generate-provider-base-urls.mjs --write',
    '// Verify:     node scripts/generate-provider-base-urls.mjs --check',
    '',
  ];
  if (language === 'python') {
    const lines = [...header];
    for (const [name, value] of items) lines.push(`${name} = ${JSON.stringify(value)}`);
    lines.push('');
    return lines.join('\n');
  }
  if (language === 'dart') {
    const lines = [...header, 'class ProviderEndpoints {', '  ProviderEndpoints._();'];
    for (const [name, value] of items) lines.push(`  static const String ${lowerCamel(name)} = ${JSON.stringify(value)};`);
    lines.push('}', '');
    return lines.join('\n');
  }
  if (language === 'browser') {
    const lines = [...header, 'window.PROVIDER_BASE_URLS = {'];
    for (const [name, value] of items) lines.push(`  ${name}: ${JSON.stringify(value)},`);
    lines.push('};', '');
    return lines.join('\n');
  }
  const lines = [...header, 'export const PROVIDER_BASE_URLS = {'];
  for (const [name, value] of items) lines.push(`  ${name}: ${JSON.stringify(value)},`);
  lines.push(language === 'ts' ? '} as const;' : '};');
  lines.push('');
  return lines.join('\n');
}

const args = process.argv.slice(2);
if (!args.includes('--write') && !args.includes('--check')) {
  console.error('usage: node scripts/generate-provider-base-urls.mjs --write|--check');
  process.exit(2);
}
const items = entries();
for (const target of targets) {
  const content = render(items, target.language);
  if (args.includes('--check')) {
    if (!existsSync(target.path) || readFileSync(target.path, 'utf8') !== content) {
      console.error(`stale provider base URL catalog: ${target.path}`);
      process.exit(1);
    }
  } else {
    mkdirSync(path.dirname(target.path), { recursive: true });
    writeFileSync(target.path, content);
  }
}
console.log(`${args.includes('--check') ? 'checked' : 'wrote'} ${targets.length} provider base URL catalogs (${items.length})`);
