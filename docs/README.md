# SDKWork Open Platform Libraries Documentation

## Audience Routing

| I am… | Read first | Then read |
| --- | --- | --- |
| Product or business | [product/prd/PRD.md](product/prd/PRD.md) | [platforms/README.md](platforms/README.md) |
| Architect | [architecture/tech/TECH_ARCHITECTURE.md](architecture/tech/TECH_ARCHITECTURE.md) | `specs/OPEN_PLATFORM_STANDARD.md` |
| WeChat developer | [api/COVERAGE.md](api/COVERAGE.md) | `specs/WECHAT_OPEN_API_STANDARD.md` |
| Other platform developer | [api/OPEN_PLATFORM_COVERAGE.md](api/OPEN_PLATFORM_COVERAGE.md) | [platforms/README.md](platforms/README.md) |
| Agent | [../AGENTS.md](../AGENTS.md) | `specs/component.spec.json` |

## Canon Documents

| Document | Path |
| --- | --- |
| Product PRD | [product/prd/PRD.md](product/prd/PRD.md) |
| Technical architecture | [architecture/tech/TECH_ARCHITECTURE.md](architecture/tech/TECH_ARCHITECTURE.md) |
| Platform matrix | [platforms/README.md](platforms/README.md) |
| WeChat coverage | [api/COVERAGE.md](api/COVERAGE.md) |
| Non-WeChat coverage | [api/OPEN_PLATFORM_COVERAGE.md](api/OPEN_PLATFORM_COVERAGE.md) |

## Related Specs

- `../sdkwork-specs/OPEN_LIBS_SPEC.md`
- `../sdkwork-specs/RUST_CODE_SPEC.md`
- `../sdkwork-specs/NAMING_SPEC.md`
- `../sdkwork-specs/CODE_STYLE_SPEC.md`
- `../sdkwork-specs/TEST_SPEC.md`
- `../sdkwork-specs/SECURITY_SPEC.md`
- `../sdkwork-specs/DOCUMENTATION_SPEC.md`
- Local standards: `../specs/WECHAT_OPEN_API_STANDARD.md`, `../specs/OPEN_PLATFORM_STANDARD.md`

## Verification

```bash
cargo test --workspace
node ../sdkwork-specs/tools/check-rust-crate-naming-standard.mjs --root .
```
