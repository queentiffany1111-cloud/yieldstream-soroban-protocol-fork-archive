<div align="center">
<img src="https://raw.githubusercontent.com/yieldstream-org/yieldstream-app/main/app/icon.svg" alt="YieldStream logo" width="80" height="80" />

# YieldStream Soroban Protocol

> **Derivative of [`yieldstream-org/yieldstream-contract`](https://github.com/yieldstream-org/yieldstream-contract)** (dual-licensed under `MIT OR Apache-2.0`, original author `YieldStream Protocol` / `CHASE3020` — see [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE)).

### Derivative Enhancements (`yieldstream-soroban-protocol`)
- **Batched Multi-Campaign Claims (`claim_many`):** Added `ClaimItem` and `YieldStreamDistributor::claim_many(recipient, claims)` so a recipient can authorize once and claim allocations across multiple Merkle distributions in a single atomic Soroban transaction.
- **Permissionless Campaign TTL Renewal (`extend_campaign_ttl`):** Added `YieldStreamDistributor::extend_campaign_ttl(distribution_id)` (emitting `ttl_ext` events) to keep untouched active distributions alive in Soroban persistent storage and prevent custodied SEP-41 funds from being orphaned by archival.

---

[![CI](https://github.com/yieldstream-org/yieldstream-contract/actions/workflows/ci.yml/badge.svg)](https://github.com/yieldstream-org/yieldstream-contract)
[![Stellar Protocol](https://img.shields.io/badge/Stellar-Protocol%2022%2F25-blue)](https://stellar.org)
[![Target](https://img.shields.io/badge/target-wasm32--v1--none-green)](https://github.com/stellar/rs-soroban-sdk)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

[Testnet contract](https://stellar.expert/explorer/testnet/contract/CC25WDHZ7SQC2UMZJHIPYM2U5ROYFXVDZMP3THMIL3IJY6HOCGGX2FPG) · [Live site](https://yieldstream-protocol.vercel.app) · [Docs](https://yieldstream-protocol.vercel.app/docs) · [Issue backlog](https://github.com/yieldstream-org/yieldstream-contract/issues)

</div>

**YieldStream** ships two Soroban contracts for the Stellar ecosystem:

1. **Merkle Distributor** — multi-tenant, high-performance airdrop and incentive
   distribution using cryptographic inclusion proofs.
2. **Token Vesting** — cliff-and-linear token vesting with integer-only unlock
   math and creator clawback for unvested balances.

> **Status:** the distributor is deployed and lifecycle-verified on **testnet**;
> the vesting contract is **not yet deployed**. Neither contract has been
> externally audited — see [SECURITY.md](./SECURITY.md). Unclaimed distributor
> funds sweep back to the creator, and vesting creators can claw back only the
> unvested balance. Open fund-safety issues are tracked in the backlog.

---

## Key Highlights

- **Multi-Tenant Architecture**: Any project or tenant can create independent distribution campaigns with customized token addresses, Merkle roots, allocation budgets, and expiration deadlines on a single deployed contract.
- **Cryptographic Security & RFC 6962 Compliance**:
  - Domain separation tags: `0x00` prefix for leaves, `0x01` prefix for internal nodes to prevent second-preimage / leaf-node ambiguity attacks.
  - Sorted sibling pairs (`min(a, b) || max(a, b)`): Eliminates proof malleability and avoids needing left/right proof direction flags.
- **State & TTL Optimization**:
  - Instance storage for global counters and administrative authority.
  - Persistent storage for distribution metadata and claimed leaf records.
  - Automatic TTL extensions on every interaction (`extend_ttl`) guaranteeing state longevity.
- **Capital Safety & Sweeping**:
  - Creator cancellation: Creators can cancel an active campaign if needed.
  - Clawback & Sweep: After expiration or cancellation, unclaimed tokens can be swept back to a designated treasury address.
- **Deterministic Test Vectors**: Validated with verifiable JSON Merkle test vectors in `test-vectors/merkle_v1.json`.

---

## Directory Structure

```text
yieldstream-contract/
├── Cargo.toml                      # Cargo workspace configuration
├── rust-toolchain.toml             # Pinned Rust toolchain and WASM targets
├── scripts/
│   └── deploy.sh                   # Automated deployment and setup script
├── docs/
│   ├── ISSUE_BACKLOG.md            # Contributor issue backlog
│   ├── UPGRADING.md                # Distributor upgradability runbook
│   └── VESTING.md                  # Vesting math, state machine, auth matrix
├── test-vectors/
│   └── merkle_v1.json              # Canonical test vectors with proofs
├── packages/sdk/                   # @yieldstream/sdk TypeScript client & Merkle tooling
├── contracts/distributor/
│   ├── Cargo.toml                  # Distributor contract manifest
│   └── src/
│       ├── lib.rs                  # Contract entrypoints and public interface
│       ├── types.rs                # Data structures (Distribution, DataKey, Status)
│       ├── errors.rs               # ContractError error codes
│       ├── storage.rs              # Instance and persistent storage helpers + TTL
│       ├── merkle.rs               # Domain-separated Merkle proof verification
│       ├── events.rs               # Structured contract lifecycle events
│       └── test/
│           ├── mod.rs              # Test harness and tree generator
│           ├── create.rs           # Creation and multi-tenant test suite
│           ├── claim.rs            # Claim verification and double-claim suite
│           ├── cancel_sweep.rs     # Cancellation and treasury sweep suite
│           └── vectors.rs          # Merkle vector conformance test suite
└── contracts/vesting/
    ├── Cargo.toml                  # Vesting contract manifest
    └── src/
        ├── lib.rs                  # create_vesting / claim / clawback / views
        ├── types.rs                # VestingSchedule, VestingStatus, DataKey
        ├── errors.rs               # Typed ContractError variants
        ├── storage.rs              # Instance/persistent keys + TTL
        ├── vesting.rs              # Integer-only cliff + linear unlock math
        ├── events.rs               # Typed vest_new / vest_clm / vest_back events
        └── test/
            ├── mod.rs              # Fixture and canonical schedule helper
            ├── create.rs           # Creation, validation, auth tests
            ├── claim.rs            # Cliff/linear/rounding/completion tests
            ├── clawback.rs         # Revocation and vested-remainder tests
            ├── views.rs            # Vesting/claimable view tests
            └── math.rs             # Overflow and revoked-snapshot unit tests
```

---

## Cryptographic Design

### 1. Leaf Hashing
Leaves commit to the distribution ID, unique index, recipient address, and token amount:
$$\text{leaf} = \text{SHA-256}(0\text{x}00 \mathbin{\Vert} \text{XDR}(\text{id}) \mathbin{\Vert} \text{XDR}(\text{index}) \mathbin{\Vert} \text{XDR}(\text{recipient}) \mathbin{\Vert} \text{XDR}(\text{amount}))$$

### 2. Sorted Node Hashing
To prevent proof manipulation, sibling pairs are sorted lexicographically:
$$\text{parent} = \text{SHA-256}(0\text{x}01 \mathbin{\Vert} \min(a, b) \mathbin{\Vert} \max(a, b))$$

---

## Smart Contract Interface

| Function | Access | Description |
|---|---|---|
| `initialize(admin)` | Admin Auth | Sets the initial contract administrator. |
| `create_distribution(creator, token, merkle_root, total_amount, num_recipients, end_time)` | Creator Auth | Creates and funds a new distribution campaign. |
| `claim(distribution_id, index, recipient, amount, proof)` | Recipient Auth | Verifies proof and transfers tokens to recipient. |
| `claim_many(recipient, claims)` | Recipient Auth | Atomically verifies and claims a batch of `ClaimItem` entries across distributions, returning total tokens claimed. |
| `extend_campaign_ttl(distribution_id)` | Permissionless | Extends persistent storage TTL for an existing distribution campaign and instance storage. |
| `cancel(distribution_id)` | Creator Auth | Cancels active distribution, halting new claims. |
| `sweep(distribution_id, to)` | Creator Auth | Sweeps remaining unclaimed tokens if expired or cancelled. |
| `get_distribution(distribution_id)` | Read-only | Returns distribution details and current status. |
| `is_claimed(distribution_id, index)` | Read-only | Checks if a leaf index has already been claimed. |
| `get_version()` | Read-only | Returns current contract code version. |
| `get_admin()` | Read-only | Returns current contract administrator address. |
| `upgrade(new_wasm_hash)` | Admin Auth | Upgrades contract WASM bytecode with version tracking (see [docs/UPGRADING.md](docs/UPGRADING.md)). |
| `compute_leaf(distribution_id, index, recipient, amount)` | Pure Helper | Computes leaf hash according to contract format. |
| `verify_proof(proof, root, leaf)` | Pure Helper | Verifies Merkle inclusion against root. |

---

## Token Vesting Contract

`contracts/vesting` adds a cliff-and-linear vesting primitive for grants, team
allocations, and investor unlock schedules. The creator escrows tokens at
creation; the beneficiary claims as tokens unlock; the creator may claw back
**only the unvested balance**. Vested-but-unclaimed tokens always remain
claimable by the beneficiary.

### Vesting model

- `start_time` — linear unlock begins here.
- `cliff_time` — nothing is claimable before this; at the cliff the portion
  accrued since `start_time` is released as a lump sum.
- `end_time` — the full `total_amount` is vested.

For `start_time <= cliff_time <= end_time` and `now >= cliff_time`:

```text
vested(now) = total_amount * (now - start_time) / (end_time - start_time)
```

All arithmetic is integer-only (`i128`/`u128`) with checked operations. There is
no floating-point math anywhere; rounding favors the contract and the final
claim releases the remainder, so the sum of claims equals the total.

### Interface

| Function | Access | Description |
|---|---|---|
| `create_vesting(creator, beneficiary, token, total_amount, start_time, cliff_time, end_time)` | Creator Auth | Funds a new schedule and escrows the total. |
| `claim(vesting_id)` | Beneficiary Auth | Transfers the currently vested, unclaimed balance. |
| `clawback(vesting_id)` | Creator Auth | Returns the unvested balance to the creator; vested tokens remain claimable. |
| `get_vesting(vesting_id)` | Read-only | Returns the schedule record. |
| `get_vesting_count()` | Read-only | Returns the number of schedules created. |
| `vested_amount(vesting_id)` | Read-only | Returns the amount vested at the current ledger time. |
| `claimable_amount(vesting_id)` | Read-only | Returns `vested - claimed`. |

See [docs/VESTING.md](docs/VESTING.md) for the state machine, authorization
matrix, rounding invariants, and clawback worked examples.

---

## Networks

| Network | Distributor | Vesting |
|---|---|---|
| Testnet | `CC25WDHZ7SQC2UMZJHIPYM2U5ROYFXVDZMP3THMIL3IJY6HOCGGX2FPG` | _not yet deployed_ |
| Mainnet | _planned — see issue discussion_ | _planned_ |

Deployed distributor demo campaigns cover the full lifecycle: escrow,
proof-based claims, double-claim rejection, completion, cancel → sweep refund.
The vesting contract is verified by its local test suite and is pending a
testnet deployment.

---

## Quickstart

### Prerequisites
- [Rust](https://rustup.rs/) (1.84+)
- WASM target: `rustup target add wasm32v1-none`
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/install) (v22+)

### Run Test Suite
```bash
cargo test --workspace
```

### Build Contract WASM
```bash
stellar contract build
```
Optimized WASM is written to:

- `target/wasm32v1-none/release/yieldstream_distributor.wasm`
- `target/wasm32v1-none/release/yieldstream_vesting.wasm`

### Deploy the distributor
```bash
./scripts/deploy.sh --network testnet --source <IDENTITY>
```

### Deploy the vesting contract
```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/yieldstream_vesting.wasm \
  --network testnet \
  --source <IDENTITY>
```
The vesting contract has no global admin or initialization step; each creator
funds and owns their own schedules.

---

## Documentation

- [Protocol documentation site](https://yieldstream-protocol.vercel.app/docs) —
  leaf/node format, full function reference, storage and TTL policy
- [TypeScript SDK (`@yieldstream/sdk`)](packages/sdk/README.md) — typed client, Merkle tree generator, and Freighter tx builders
- [Vesting contract reference](docs/VESTING.md) — schedule math, state machine, auth matrix, clawback semantics
- [Contributing guide](CONTRIBUTING.md)
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Issue backlog](docs/ISSUE_BACKLOG.md)
- [Open issues](https://github.com/yieldstream-org/yieldstream-contract/issues) — pick one and ask to be assigned

## Maintainers

| | |
|---|---|
| Owner / lead | [@CHASE3020](https://github.com/CHASE3020) |
| Triage | Applications and PRs answered within 48h, review within 5 days |
| Security | [Private disclosure](https://github.com/yieldstream-org/yieldstream-contract/security/advisories/new) |

Part of the [YieldStream org](https://github.com/yieldstream-org) — see also
[`yieldstream-sdk`](https://github.com/yieldstream-org/yieldstream-sdk) and
[`yieldstream-app`](https://github.com/yieldstream-org/yieldstream-app).

## Contributors

<a href="https://contrib.rocks/image?repo=yieldstream-org/yieldstream-contract">
<img src="https://contrib.rocks/image?repo=yieldstream-org/yieldstream-contract" alt="Contributors" />
</a>

## License

Dual-licensed at the recipient's option under either the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE).
