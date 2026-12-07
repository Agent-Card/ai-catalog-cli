# Spec compatibility matrix

The AI Catalog specification ([`Agent-Card/ai-catalog`](https://github.com/Agent-Card/ai-catalog))
and this CLI are released independently, so they can drift. This table records
which CLI release targets which specification version.

| CLI version | Spec version (`specVersion`) | Spec revision | Library crates | Status |
| ----------- | ---------------------------- | ------------- | -------------- | ------ |
| 0.10.0 (current) | `0.9` | [`v0.9.0`](https://github.com/Agent-Card/ai-catalog/releases/tag/v0.9.0) (`19208af`) | `0.9.x` | Supported |
| 0.9.0       | `0.9`                        | [`v0.9.0`](https://github.com/Agent-Card/ai-catalog/releases/tag/v0.9.0) (`19208af`) | `0.9.x` | Supported |
| 0.4.0       | pre-release draft (emitted `1.0`) | none (before the first spec tag) | `0.4.x` | Unsupported |
| 0.3.0       | pre-release draft (emitted `1.0`) | none | `0.3.x` | Unsupported |
| 0.2.0 – 0.2.2 | pre-release draft (emitted `1.0`) | none | `0.2.x` | Unsupported |
| 0.1.0       | pre-release draft (emitted `1.0`) | none | `0.1.x` | Unsupported |

## How to read this

- **Spec version** is the value the CLI writes to `specVersion` in documents it
  creates (`catalog add`, `search`, local registry). The constant
  `SUPPORTED_SPEC_VERSION` in `src/lib.rs` is the single source of truth.
- **Spec revision** is the tag/commit of the specification the release was
  checked against. The spec says implementations should record this separately,
  because the `0.9` release candidate can change before 1.0 without a version
  bump. Spec commits after the listed revision are **not** covered until a row
  says so.
- Before `0.9.0`, the spec had no tagged release and the CLI emitted
  `specVersion: "1.0"` for draft documents. Those releases do not conform to the
  released `0.9` spec.
- Protocol behaviour (validation, trust, OCI) comes from the
  [`ai-catalog-rust`](https://github.com/Agent-Card/ai-catalog-rust) crates, which
  version in lockstep with the spec.

## Maintaining this table

When you bump the spec target or cut a release:

1. Update `SUPPORTED_SPEC_VERSION` if the `specVersion` changes.
2. Add or update the top row (CLI version, spec revision, crate versions).
3. Mark rows that no longer match the current spec as `Unsupported`.
