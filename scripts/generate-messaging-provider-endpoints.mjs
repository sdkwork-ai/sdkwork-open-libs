// Generates the messaging frontend provider endpoint catalog from open-libs.
//
// Source of truth: crates/sdkwork-open-messaging/src/providers.rs
// Output is consumed only through the generated module; do not edit it by hand.

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const providersPath = path.join(repoRoot, 'crates', 'sdkwork-open-messaging', 'src', 'providers.rs');
const defaultTarget = path.resolve(
  repoRoot,
  '..',
  'sdkwork-messaging',
  'apps',
  'sdkwork-messaging-pc',
  'packages',
  'sdkwork-messaging-pc-admin-notify',
  'src',
  'generated',
  'messagingProviderEndpoints.ts',
);

function parseConfigs(source) {
  const constants = new Map();
  const constRe = /pub const ([A-Z0-9_]+): &str =\s*r#"([\s\S]*?)"#;/g;
  for (const match of source.matchAll(constRe)) constants.set(match[1], JSON.parse(match[2]));
  const entries = (arrayName) => {
    const marker = `pub const ${arrayName}:`;
    const start = source.indexOf(marker);
    const end = source.indexOf('];', start);
    if (start < 0 || end < 0) throw new Error(`missing array ${arrayName}`);
    const block = source.slice(start, end);
    return [...block.matchAll(/\("([^"]+)", ([A-Z0-9_]+)\)/g)].map(([, provider, constantName]) => {
      const config = constants.get(constantName);
      if (!config) throw new Error(`missing config ${constantName}`);
      return [provider, config];
    });
  };
  return { email: entries('EMAIL_PROVIDER_CONFIGS'), sms: entries('SMS_PROVIDER_CONFIGS') };
}

function renderCatalog() {
  const source = readFileSync(providersPath, 'utf8');
  const { email, sms } = parseConfigs(source);
  const emailApiBaseUrls = email
    .filter(([, config]) => typeof config.apiBaseUrl === 'string')
    .map(([provider, config]) => [provider, config.apiBaseUrl]);
  const smsEndpoints = sms
    .filter(([, config]) => typeof config.endpoint === 'string' || typeof config.apiBaseUrl === 'string')
    .map(([provider, config]) => [provider, config.endpoint ?? config.apiBaseUrl]);
  const lines = [
    '// GENERATED FILE - DO NOT EDIT BY HAND.',
    '// Source of truth: sdkwork-open-libs crates/sdkwork-open-messaging/src/providers.rs.',
    '// Regenerate: node scripts/generate-messaging-provider-endpoints.mjs --write',
    '// Verify:     node scripts/generate-messaging-provider-endpoints.mjs --check',
    '',
    "export const MESSAGING_EMAIL_API_BASE_URLS = {",
  ];
  for (const [provider, value] of emailApiBaseUrls) lines.push(`  ${JSON.stringify(provider)}: ${JSON.stringify(value)},`);
  lines.push("} as const;", '', "export const MESSAGING_SMS_ENDPOINTS = {");
  for (const [provider, value] of smsEndpoints) lines.push(`  ${JSON.stringify(provider)}: ${JSON.stringify(value)},`);
  lines.push("} as const;", '');
  return { content: lines.join('\n'), counts: { email: emailApiBaseUrls.length, sms: smsEndpoints.length } };
}

const args = process.argv.slice(2);
const targetIndex = args.indexOf('--target');
const target = targetIndex >= 0 ? path.resolve(args[targetIndex + 1]) : defaultTarget;
const { content, counts } = renderCatalog();
if (args.includes('--check')) {
  const current = readFileSync(target, 'utf8');
  if (current !== content) {
    console.error(`generated catalog is stale: ${target}`);
    process.exit(1);
  }
  console.log(`messaging provider endpoint catalog is current (${counts.email} email, ${counts.sms} sms)`);
} else {
  mkdirSync(path.dirname(target), { recursive: true });
  writeFileSync(target, content);
  console.log(`wrote ${target} (${counts.email} email, ${counts.sms} sms)`);
}
