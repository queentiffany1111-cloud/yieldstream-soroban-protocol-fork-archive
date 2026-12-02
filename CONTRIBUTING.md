# Contributing to YieldStream

Thanks for your interest in improving YieldStream — Soroban contracts for
on-chain token distribution and vesting on Stellar.

The workspace contains two contracts:

- `contracts/distributor` — multi-tenant Merkle airdrop distributor.
- `contracts/vesting` — cliff-and-linear token vesting with creator clawback.

## Before you start

- Pick an issue and leave a comment asking to be assigned **before** opening a
  PR. Issues labeled `good-first-issue` are a great starting point.
- If your idea isn't tracked yet, open an issue first and wait for maintainer
  feedback before building.

## Development setup

1. Install a current stable Rust toolchain (`rustup`). The pinned targets
   (`wasm32v1-none`, `wasm32-unknown-unknown`) are installed automatically from
   `rust-toolchain.toml`.
2. Install the Stellar CLI: https://stellar.org/developers
3. Build and test:

   ```bash
   cargo test --workspace                          # native test suite (soroban-sdk testutils)
   cargo fmt --all --check
   cargo clippy --all-targets -- -D warnings
   cargo build --release --target wasm32-unknown-unknown -p yieldstream-distributor
   cargo build --release --target wasm32-unknown-unknown -p yieldstream-vesting
   ```

## Pull request guidelines

- One logical change per PR. Link the issue it closes (`Closes #123`).
- **Every behavior change needs a test.** Keep a 1:1 discipline of feature →
  test function in `contracts/distributor/src/test/` or
  `contracts/vesting/src/test/`. New vesting boundary conditions (before cliff,
  at cliff, mid-stream, full vest, clawback, unauthorized caller) must be
  covered explicitly.
- Merkle hashing changes must keep the repo RFC 6962-compliant (domain
  separation `0x00`/`0x01`, sorted sibling pairs) and must not break the
  canonical vectors in `test-vectors/merkle_v1.json`. If a change legitimately
  alters vector semantics, regenerate them via the vector tests and call it
  out explicitly in the PR description.
- CI (`cargo fmt`, `clippy -D warnings`, tests, WASM build) must pass.
- Keep storage-footprint in mind: we extend TTLs deliberately, don't add
  persistent entries without justification.

### Contract invariants (both contracts)

- **No floating point.** Use `i128`/`u128`/`u64` and basis points for splits.
  Vesting math must use checked arithmetic; see `contracts/vesting/src/vesting.rs`.
- **No `.unwrap()` or `.expect()` in production code.** They are only allowed in
  `#[cfg(test)]` modules. Return a typed `ContractError` instead.
- **Authorize the exact actor on every state-changing entrypoint.** The signer
  must be the stored creator/beneficiary or the explicit creation argument, not
  an arbitrary caller-supplied address.
- **Use typed errors and events.** Add variants to `src/errors.rs` and payload
  structs to `src/events.rs`; do not emit untyped tuples.
- **Respect the storage model.** Instance keys for global counters, persistent
  keys for per-record state, with TTL bumps on read and write.

## Code style

- `cargo fmt` output, no exceptions.
- Errors: add variants to `src/errors.rs` with a `#[notoc]`-friendly doc
  comment; never `panic!` in contract code — return `Error`.
- Public entrypoints live in `src/lib.rs` and stay thin: validate → storage
  op → event. Logic belongs in `merkle.rs` / `storage.rs`.

## Communication

- Bug reports and feature requests: GitHub issues.
- Security issues: see [SECURITY.md](SECURITY.md). Do **not** open a public
  issue for vulnerabilities.

## License

By contributing, you agree that your contributions will be licensed under both
the MIT License (`LICENSE-MIT`) and Apache License 2.0 (`LICENSE-APACHE`), at
the recipient's option.

## Code of conduct

Participation in this repository and every other `yieldstream-org`
space is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Reporting
concerns is described there.
