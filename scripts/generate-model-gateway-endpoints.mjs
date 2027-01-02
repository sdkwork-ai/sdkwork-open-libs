// Generates model-provider endpoint catalogs for frontend consumers from open-libs.
// Source of truth: crates/sdkwork-open-model/src/model_gateway.rs
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const sourcePaths = [
  path.join(repoRoot, 'crates', 'sdkwork-open-model', 'src', 'model_gateway.rs'),
  path.join(repoRoot, 'crates', 'sdkwork-open-model', 'src', 'openai.rs'),
  path.join(repoRoot, 'crates', 'sdkwork-open-model', 'src', 'anthropic.rs'),
  path.join(repoRoot, 'crates', 'sdkwork-open-model', 'src', 'gemini.rs'),
  path.join(repoRoot, 'crates', 'sdkwork-open-model', 'src', 'openrouter.rs'),
  path.join(repoRoot, 'crates', 'sdkwork-open-model', 'src', 'model_providers.rs'),
];
const targets = [
  path.resolve(repoRoot, '..', 'sdkwork-cloudrouter', 'apps', 'sdkwork-cloudrouter-pc', 'packages', 'sdkwork-cloudrouter-pc-admin-upstream', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-modelkit', 'sdkwork-modelkit-pc-react', 'packages', 'sdkwork-modelkit-workspace', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-local-router', 'apps', 'sdkwork-modelkit-pc', 'packages', 'sdkwork-modelkit-workspace', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-local-router', 'apps', 'sdkwork-local-router-pc', 'packages', 'sdkwork-local-api-proxy', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-local-router', 'apps', 'sdkwork-modelkit-pc', 'packages', 'sdkwork-modelkit-relay', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-vhtml', 'packages', 'generation', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-agentstudio', 'apps', 'sdkwork-agentstudio-pc', 'packages', 'sdkwork-agentstudio-pc-infrastructure', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-codebox', 'apps', 'sdkwork-codebox-pc', 'packages', 'sdkwork-codebox-provider', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-video-cut', 'apps', 'sdkwork-video-cut-pc', 'packages', 'sdkwork-autocut-types', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'client', 'ui-sdkwork-image-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'client', 'ui-sdkwork-video-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'client', 'ui-sdkwork-voice-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'client', 'ui-sdkwork-music-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'client', 'ui-sdkwork-image-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'client', 'ui-sdkwork-video-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'client', 'ui-sdkwork-voice-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'client', 'ui-sdkwork-music-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-video-cut', 'scripts', 'generated', 'modelGatewayEndpoints.generated.mjs'),
  path.resolve(repoRoot, '..', 'sdkwork-models', 'tools', 'generated', 'modelGatewayEndpoints.generated.mjs'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'scripts', 'generated', 'modelGatewayEndpoints.generated.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'scripts', 'generated', 'modelGatewayEndpoints.generated.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'account', 'deepseek-account', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'account', 'deepseek-auth', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'client', 'ui-settings-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'host', 'sdkwork-oem', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'llm', 'llm-deepseek', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'web', 'web-deepseek-api', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'packages', 'web', 'web-search-deepseek', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-birdcoder2', 'scripts', 'generated', 'modelGatewayEndpoints.generated.mjs'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'account', 'deepseek-account', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'account', 'deepseek-auth', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'client', 'ui-settings-models', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'host', 'sdkwork-oem', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'llm', 'llm-deepseek', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'web', 'web-deepseek-api', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'packages', 'web', 'web-search-deepseek', 'src', 'generated', 'modelGatewayEndpoints.ts'),
  path.resolve(repoRoot, '..', 'sdkwork-daxuedazi', 'scripts', 'generated', 'modelGatewayEndpoints.generated.mjs'),
  path.resolve(repoRoot, '..', 'sdkwork-cloudrouter', 'scripts', 'generated', 'modelGatewayEndpoints.generated.mjs'),
];

function parseConstants(source) {
  const re = /pub const ([A-Z0-9_]+): &str =\s*"([^"]+)";/g;
  return [...source.matchAll(re)].map(([, name, value]) => [name, value]);
}

function renderCatalog(target) {
  const entries = sourcePaths.flatMap((sourcePath) =>
    parseConstants(readFileSync(sourcePath, 'utf8')),
  );
  if (entries.length === 0) throw new Error('no model gateway endpoints found');
  const lines = [
    '// GENERATED FILE - DO NOT EDIT BY HAND.',
    '// Source of truth: sdkwork-open-libs crates/sdkwork-open-model/src (model_gateway.rs, openai.rs, anthropic.rs, gemini.rs, openrouter.rs, model_providers.rs).',
    '// Regenerate: node scripts/generate-model-gateway-endpoints.mjs --write',
    '// Verify:     node scripts/generate-model-gateway-endpoints.mjs --check',
    '',
    'export const MODEL_GATEWAY_ENDPOINTS = {',
  ];
  for (const [name, value] of entries) lines.push(`  ${name}: ${JSON.stringify(value)},`);
  lines.push(target.endsWith('.ts') ? '} as const;' : '};', '');
  return { content: lines.join('\n'), count: entries.length };
}

const args = process.argv.slice(2);
const selected = args.includes('--target') ? [path.resolve(args[args.indexOf('--target') + 1])] : targets;
if (args.includes('--check')) {
  for (const target of selected) {
    const { content } = renderCatalog(target);
    if (!existsSync(target) || readFileSync(target, 'utf8') !== content) {
      console.error(`generated catalog is stale: ${target}`);
      process.exit(1);
    }
  }
  const { count } = renderCatalog(selected[0]);
  console.log(`model gateway endpoint catalog is current (${count})`);
} else {
  for (const target of selected) {
    const { content, count } = renderCatalog(target);
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, content);
    console.log(`wrote ${target} (${count})`);
  }
}
