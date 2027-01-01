# Architecture Documentation

This directory holds the technical architecture Canon for `sdkwork-open-libs`.

## Canon Directory Splitting Rules

- `tech/TECH_ARCHITECTURE.md` is the single architecture authority; decisions are recorded as ADRs under `decisions/` when needed.
- Split by system boundary (protocol, payment, domain crates) only when one document exceeds a reviewable screen; index each file here.
- Cite `ARCHITECTURE_DECISION_SPEC.md` for decision semantics and `RUST_CODE_SPEC.md` for crate structure; do not restate them.
- Every architecture document declares `Status` and `Owner`.

## Documents

- [tech/TECH_ARCHITECTURE.md](tech/TECH_ARCHITECTURE.md)
