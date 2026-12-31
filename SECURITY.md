# Security policy

## Supported versions

The project is pre-1.0. Only the latest `0.1.x` release and the current
`main` branch receive security fixes.

## Reporting a vulnerability

Do not open a public issue for a security problem.

Use GitHub private vulnerability reporting:

https://github.com/xtop-cli/xtop/security/advisories/new

Include the affected version or commit, the platform, reproduction steps and
the impact. Do not include secrets, tokens, private keys or personal data.

## Security model

- The kernel is self-contained: it links no `xtop-*` contract crate and no
  `wasmi`. The data model, render contract and addon JSON protocol are
  kernel-local copies; external authors use the published `0.1.1` API
  crates.
- Plugin and effect addons are helper processes with the user's privileges.
  Reads and writes go through the kernel's capability-checked
  `PluginContext`; a bypass of these checks is a security defect. The
  process boundary is the isolation, not a sandbox.
- WASM runtime widgets run in an external `xtop-wasm-host` helper process
  constrained by wasmi fuel, a memory cap, a single allowed host import and
  rectangle clipping. The kernel does not link wasmi, but the helper runs with
  the user's privileges. The kernel discovers the helper through
  `XTOP_WASM_HOST`, next to `xtop`, or on `PATH`; when it is missing, WASM
  widgets are skipped.
- Process termination is limited to processes owned by the current user.
- Hardware data is never fabricated; unavailable sources produce honest
  empty states.

## Release verification

Release archives are published with `SHA256SUMS`. The checksums file is
signed keyless with cosign and the archives carry a build provenance
attestation. Verify before installing:

```
cosign verify-blob \
  --bundle SHA256SUMS.bundle \
  --certificate-identity "https://github.com/xtop-cli/xtop/.github/workflows/release.yml@refs/tags/v0.1.0" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  SHA256SUMS
sha256sum -c SHA256SUMS
```
