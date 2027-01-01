# Repository Guidelines

Domain: `integration`  
Capability: `open-platform-clients`  
Type: **reusable multi-platform Rust client library workspace** (no runnable application surface)  
Repository-kind: `foundation-dependency`

## SDKWORK Soul

Read `../sdkwork-specs/SOUL.md` before executing repository tasks.

## SDKWORK Standards

Canonical entrypoint: `../sdkwork-specs/README.md`. Do not copy root standards into this repository.

## Application Identity

This repository is a reusable open-platform client library workspace, not an SDKWork application root. It has no `agent.app.config.json`, `apps/`, `apis/`, `sdks/`, or deployment surface.

## Local Dictionary Structure

- `crates/` — one crate per platform or shared concern; see README for the matrix.
- `specs/` — repository component contract and local standards.
- `docs/` — PRD, technical architecture, platform matrix, coverage matrices.
- `scripts/` — thin verification entrypoints.

## Documentation Canon

- [docs/README.md](docs/README.md)
- [docs/platforms/README.md](docs/platforms/README.md)
- [docs/product/prd/PRD.md](docs/product/prd/PRD.md)
- [docs/architecture/tech/TECH_ARCHITECTURE.md](docs/architecture/tech/TECH_ARCHITECTURE.md)
- [docs/api/COVERAGE.md](docs/api/COVERAGE.md)
- [docs/api/OPEN_PLATFORM_COVERAGE.md](docs/api/OPEN_PLATFORM_COVERAGE.md)

## Spec Resolution Order

1. This `AGENTS.md`.
2. `specs/component.spec.json`, `specs/WECHAT_OPEN_API_STANDARD.md`, and `specs/OPEN_PLATFORM_STANDARD.md`.
3. `../sdkwork-specs/OPEN_LIBS_SPEC.md`, `../sdkwork-specs/README.md`, and task-specific root specs.
4. Implementation files.

## Required Specs By Task Type

| Task | Required specs |
| --- | --- |
| Agent/workflow rules | `../sdkwork-specs/SOUL.md`, `../sdkwork-specs/AGENTS_SPEC.md`, `../sdkwork-specs/SDKWORK_WORKSPACE_SPEC.md` |
| Any Rust change | `../sdkwork-specs/CODE_STYLE_SPEC.md`, `../sdkwork-specs/NAMING_SPEC.md`, `../sdkwork-specs/RUST_CODE_SPEC.md` |
| Shared core or token/mode change | `specs/OPEN_PLATFORM_STANDARD.md`, `specs/WECHAT_OPEN_API_STANDARD.md`, `../sdkwork-specs/SECURITY_SPEC.md`, `../sdkwork-specs/TEST_SPEC.md` |
| WeChat platform change | `specs/WECHAT_OPEN_API_STANDARD.md` |
| Alipay/Weibo/X/Meta/Google/Apple change | `specs/OPEN_PLATFORM_STANDARD.md` |
| OAuth provider registry, token exchange, identity, or consumer integration change | `../sdkwork-specs/OPEN_LIBS_SPEC.md`, `specs/OPEN_PLATFORM_STANDARD.md`, `../sdkwork-specs/IAM_OAUTH_SPEC.md` when the consumer is IAM |
| Payment/signature change | both local standards, `../sdkwork-specs/SECURITY_SPEC.md`, `../sdkwork-specs/PAYMENT_SCOPE_SPEC.md` |
| Documentation | `../sdkwork-specs/DOCUMENTATION_SPEC.md` |
| Verification | `../sdkwork-specs/TEST_SPEC.md`, `../sdkwork-specs/QUALITY_GATE_SPEC.md` |

## Local Rules

- Platform crates depend on `sdkwork-open-core` (and `sdkwork-open-payment` where they adapt payments); they MUST NOT depend on another platform crate. Only facade crates (`sdkwork-wechat`, `sdkwork-open`) may compose platforms.
- Business APIs accept mode-independent platform clients; credential/platform mode branching belongs only to authentication, signing, or token acquisition.
- Never log, format into errors, or expose access tokens, app secrets, private keys, API keys, or payment secrets.
- Any endpoint added to a platform client MUST have a mock-transport test; WeChat official catalog additions MUST keep `catalog::ENDPOINTS` in sync.
- Provider metadata, OAuth authorization-code exchange, identity/userinfo resolution, and OIDC id_token verification are defined in `sdkwork-open::oauth`; consumers own policy/persistence/claim mapping only (`../sdkwork-specs/OPEN_LIBS_SPEC.md`).
- Use `cargo test --workspace` and the narrow spec validators; do not add network calls to tests.

## Code Style Rules

- Follow `../sdkwork-specs/CODE_STYLE_SPEC.md`, `../sdkwork-specs/NAMING_SPEC.md`, and `../sdkwork-specs/RUST_CODE_SPEC.md` for authored Rust source, Cargo manifests, and crate naming.
- Dynamic progressive loading: load only the task-selected specs and the touched language spec on demand; language-specific specs are on-demand only. Do not load unrelated platform, UI, or deployment specs for an unrelated task.
- Never log, format into errors, or expose access tokens, app secrets, private keys, API keys, or payment secrets.

## Build, Test, and Verification

- Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` in this Rust workspace.
- Repository verification also runs `node ../sdkwork-specs/tools/check-rust-crate-naming-standard.mjs --root .`, `node ../sdkwork-specs/tools/check-rust-manifest-standard.mjs --root .`, `node ../sdkwork-specs/tools/audit-repository-baseline.mjs --root .`, and the open-libs guard/AGENTS sync checks.
- This repository has no pnpm script surface; when packaging or GitHub workflow integration is touched, follow `../sdkwork-specs/PNPM_SCRIPT_SPEC.md` and `../sdkwork-specs/GITHUB_WORKFLOW_SPEC.md`.
- Any list/search or pagination contract added later MUST follow `../sdkwork-specs/PAGINATION_SPEC.md` and run `../sdkwork-specs/tools/check-pagination.mjs`.
- Report commands and outputs as evidence before claiming completion (`../sdkwork-specs/TEST_SPEC.md`, `../sdkwork-specs/QUALITY_GATE_SPEC.md`).

## Agent Execution Rules

- Start from the nearest `AGENTS.md`; resolve this repository contract, then only the task-specific global specs from `../sdkwork-specs/README.md`.
- Edit narrowly: platform crates depend on `sdkwork-open-core` (and `sdkwork-open-payment` where they adapt payments); only facade crates compose platforms. Business APIs accept provider-neutral clients; mode branching belongs only to authentication, signing, or token acquisition.
- Every endpoint added to a platform client MUST have a mock-transport test; no network calls in tests. Provider metadata and OAuth protocol behavior belong in `sdkwork-open::oauth`; consumers own policy/persistence/claim mapping only.
- Stop and report when a required standard path, provider descriptor, capability contract, or verification command is missing or ambiguous.

## Human Review Rules

- Human review owns irreversible direction, breaking public API or naming changes, security exceptions, migrations, and destructive operations.
- Do not delete git-tracked paths or directory trees without explicit human confirmation; enumerate exact paths before any deletion.
- A standards exception requires governance review and must name the provider, capability, consumer path, owner, expiry, and replacement plan.
<!-- SDKWORK-OPEN-LIBS-STANDARD: v1 -->
## Open Platform Integration

Third-party open platform work: OAuth/OIDC and social login, mini programs, official accounts/open-platform authorization, payments, cloud, messaging, storage, open APIs, webhooks, and media — MUST follow `../sdkwork-specs/OPEN_LIBS_SPEC.md`.

- Provider protocol definitions, endpoints/metadata, signing, cryptography, token exchange, userinfo parsing, and webhook verification live in `sdkwork-open-libs`; this repository MUST NOT reimplement them or call provider endpoints directly.
- Load `OPEN_LIBS_SPEC.md` only when the task reaches a third-party integration boundary, then load only the consumed capability crate/facade rules. Do not add provider endpoints to this block or AGENTS.md.
- Before completing such work, run `node ../sdkwork-specs/tools/check-open-libs-standard.mjs --root .`. A migration gap requires an entry in `specs/open-libs-exceptions.json` with owner and expiry.

Authority: `../sdkwork-specs/OPEN_LIBS_SPEC.md`.
<!-- /SDKWORK-OPEN-LIBS-STANDARD: v1 -->

<!-- SDKWORK-OEM-DEPLOYMENT-STANDARD: v1 -->
## OEM Deployment And Release (Progressive Loading)

An OEM/white-label build selects exactly one binding from `etc/oem/oem.catalog.json` and
`etc/oem/<key>/oem.json` by its registrable domain. `--oem-domain <domain>` and
`SDKWORK_OEM_DOMAIN` are the only OEM selection inputs on every user-facing entrypoint
(authoring, development, build, registration, gates, and deployment). The binding key and the
recorded `SDKWORK_OEM` value are provenance, never selectors; there is no `--oem <key>` alias.
Load the following authority sections only when the current task touches OEM binding, domain
selection, release/packaging, access-token generation, developer credentials, or deployment.
Do not eagerly load them for unrelated work.

1. `../sdkwork-specs/OEM_DEPLOYMENT_SPEC.md` §2-§9 — catalog/binding, selection, lifecycle origins,
   surface anchors and set validation.
2. `../sdkwork-specs/OEM_SURFACE_CONFIG_SPEC.md` §2-§7 — explicit `--oem-domain`, domain-named
   surface-config sets, build context and artifact readback.
3. `../sdkwork-specs/OEM_NATIVE_IDENTITY_SPEC.md` §1, §2, §2.8 — the domain-derived native
   application id, the application and surface segment, and the module packaging projection.
4. `../sdkwork-specs/APP_ACCESS_TOKEN_SPEC.md` §2.1, §8 — OEM token matrix and runtime API refresh.
5. `../sdkwork-specs/IAM_APPLICATION_BOOTSTRAP_SPEC.md` §5.2 — domain-isolated local developer profile.
6. `../sdkwork-specs/PACKAGING_SPEC.md` §4.0, `../sdkwork-specs/RELEASE_SPEC.md` §4, and
   `../sdkwork-specs/GITHUB_WORKFLOW_SPEC.md` §4 — access-token env hook, artifact identity, and
   release preflight.
7. `../sdkwork-specs/SDKWORK_DEPLOY_SPEC.md` §16 — OEM deployment and remote access.
8. `../sdkwork-specs/OEM_BRANDING_SPEC.md` — only when installed/desktop brand identity is touched.

Rules (the linked specs remain authoritative):

- Every OEM-resolving entrypoint MUST accept `--oem-domain <domain>` or
  `SDKWORK_OEM_DOMAIN` and MUST NOT accept a binding key as a selection (no `--oem <key>`
  compatibility alias and no selection from a recorded `SDKWORK_OEM` value). Release, package,
  and public-token generation MUST pass the domain explicitly; the catalog default is never a
  release input.
- The installed native application id MUST be derived from the selected domain by
  `../sdkwork-specs/tools/oem-native-identity.mjs` (base plus application/surface segment:
  `com.sdkwork.<application>[.<surface>]` for the family, `<oem-base>.<application>[.<surface>]`
  for an OEM build, bare `<oem-base>` for the OEM primary product). Never hand-type an
  `applicationId`, `bundleName`, `CFBundleIdentifier`, Tauri `identifier`, electron-builder
  `appId`, Capacitor `appId`, or `agent.app.config.json` identifier; null identifiers are
  required for surfaces with no native identity (mini-program, browser-only, SDK). Check with
  `node ../sdkwork-specs/tools/audit-oem-native-identity.mjs --root . --strict`.
- For a client architecture build, materialize/verify the selected domain's build context:
  `node ../sdkwork-specs/tools/oem-build-context.mjs --root . --oem-domain <domain>`
  (add `--check` in a read-only gate). This writes the canonical carriers and the
  domain-named OEM env set `etc/oem/<key>/config/<domain>/<domain>.<surfaceId>.<profileId>.<env|json>`.
- For a server/container release, do not switch OEMs by rewriting tracked topology carriers. Use
  `oem-release-env.mjs --root . --oem-domain <domain>` to render binding-owned runtime env into
  isolated package inputs and run the binding gate with `--release-context`. The canonical
  container image is OEM-neutral; the domain-isolated install bundle carries and verifies the OEM
  identity.
- OEM-hosting container modules expose one idempotent release command:
  `bin/docker-release.sh --environment <env> --oem-domain <domain> [--version <v>] --yes`.
  The explicit domain selects one binding for preflight, image/package identity, backup, deploy,
  and health verification. Repeated execution for the same healthy identity reuses verified
  artifacts and is a no-op; mismatched source/OEM under an existing tag fails closed.
- OEM container pre-change backups contain Docker installer packages only, with no database dump
  or runtime volume archive, and retain the newest five verified packages.
- The OEM env file is the build input. It carries the selected binding's API base URL, application
  entry base URL, and public application token. Build, package, and deploy MUST use the file for
  the same domain; never build from the canonical default-brand env and rewrite its base URL or
  token after compilation. That pairs another brand's token with the customer IAM and fails with
  `40103 invalid or expired IAM access token`.
- Build and package wrappers MUST accept/forward `--oem-domain <domain>` (or export
  `SDKWORK_OEM_DOMAIN` to every child tool), including `sdkwork-app build`, browser/app builds,
  `bin/apps-build.sh`, `bin/apps-package.sh`, `bin/apps-pkg-installer.sh`, and
  `bin/docker-image.sh build`. A missing domain for an OEM-hosting module fails before output and
  names the OEM env path to use.
- The GitHub packaging entrypoint MUST pass the `oem_domain` input to the reusable
  `sdkwork-package.yml` workflow (falling back to the repository variable
  `SDKWORK_OEM_DOMAIN`). A reusable workflow run for a module with `etc/oem/oem.catalog.json`
  and no domain fails at the release-token preflight.
- Public application tokens are generated locally but require the OEM domain. A signed runtime
  token refresh MUST call the selected binding's `environments.<environment>.iamBaseUrl` at
  `appAccessTokens.create`; a missing local developer fails closed.
- Local developer profiles live only at `~/.sdkwork/iam-bootstrap/<domain>/<profile>.json`;
  issued credential bundles live only at
  `~/.sdkwork/oem/<domain>/<application-code>/credentials/<profile-id>.json`. Never read the
  flat/legacy profile or a sibling domain's credential.
- Packaging of every application architecture/OS runs `../sdkwork-specs/tools/release-access-token-hook.mjs`
  (or the reusable workflow's release-token preflight) before build, with anchor enforcement;
  a missing, stale, foreign or placeholder token env file blocks the run.
- Remote deployment for a selected OEM domain uses key-based non-interactive
  `ssh ubuntu@api.<brand.primaryDomain>` (production API role host; tier hosts use
  `api-<tier>.<brand.primaryDomain>`). Never deploy to another OEM's host, prompt for a password,
  or fall back when the key/developer is missing.
- Deployment entrypoints (`bin/apps-deploy.sh`, `bin/docker-deploy.sh`, and the bundle
  `deploy.sh`) MUST require `--oem-domain <domain>` for an OEM-hosting module, verify the built
  artifact/runtime document records that OEM key, binding digest, API origin, and application
  origin (and, for browser artifacts, that the dist embeds the selected OEM env token), and print
  the OEM env configuration paths they verified. A deployment without a domain or with an
  artifact from a sibling/default OEM fails before SSH or mutation.
- The server's default invite-free login (`login_required=false`) never substitutes for the
  domain-local developer credential.

Do not hand-edit this block; edit the owning sync tool or authority spec and rerun:
`node ../sdkwork-specs/tools/sync-agent-oem-standard.mjs --root . --apply`.
<!-- /SDKWORK-OEM-DEPLOYMENT-STANDARD: v1 -->
