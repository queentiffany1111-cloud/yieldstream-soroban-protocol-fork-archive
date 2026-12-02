# Security Policy

## Reporting a vulnerability

If you find a security issue in the YieldStream distributor or vesting
contracts, or their tooling, please report it **privately**:

- Use [GitHub private vulnerability disclosure](https://github.com/yieldstream-org/yieldstream-contract/security/advisories/new), or
- Open a draft security advisory against the repository.

Please do **not** open a public issue for vulnerabilities.

## Audit status

**Neither contract has been externally audited.** The distributor is deployed
to Stellar testnet only; the vesting contract is not yet deployed. There is no
mainnet deployment.

The safeguards that exist are in-repo:

- 57 tests (26 distributor, 31 vesting) covering happy paths, boundary
  conditions, unauthorized callers, and checked integer math.
- RFC 6962 domain separation with sorted-pair proofs and deterministic vectors
  pinned in `test-vectors/merkle_v1.json` for the distributor.
- Integer-only cliff/linear vesting with clawback limited to unvested funds for
  the vesting contract.
- CI running `cargo fmt --check`, `clippy -D warnings`, the full workspace
  suite, and WASM builds on every push.

Do not custody mainnet funds with either contract. Known open fund-safety
issues are tracked publicly in the issue backlog rather than hidden.

## Scope

Security-relevant surfaces include:

**Distributor (`contracts/distributor`):**

- Merkle proof verification (`src/merkle.rs`) — proof malleability,
  second-preimage, leaf/internal domain separation (RFC 6962)
- Claim accounting and double-claim prevention (`src/storage.rs`, `src/lib.rs`)
- Token custody, cancellation and sweep paths (fund-loss vectors)
- Multi-tenant isolation — one tenant must never affect another's state
- TTL / ledger-footprint correctness under adversarial interaction patterns

**Vesting (`contracts/vesting`):**

- Cliff and linear unlock math (`src/vesting.rs`) — integer overflow/underflow,
  rounding direction, clamps at `end_time`, and revoked-snapshot behavior
- Clawback accounting — only unvested funds may leave to the creator; vested
  funds must remain claimable by the beneficiary
- Authorization exactness — only the beneficiary may claim, only the creator may
  claw back
- Escrow solvency — contract balance must always cover outstanding vested
  claims plus the unvested balance
- TTL correctness so a schedule cannot silently expire and orphan escrow

## Response window

We aim to acknowledge reports within **72 hours** and ship a fix or mitigation
plan within **14 days** for confirmed issues affecting funds.

## Disclosure

We coordinate disclosure with the reporter and will credit findings in the
advisory once fixed, at the reporter's preference.
