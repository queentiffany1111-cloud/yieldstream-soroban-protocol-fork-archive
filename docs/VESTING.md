# YieldStream Vesting Contract

Reference for `contracts/vesting`: a cliff-and-linear token vesting primitive
with creator clawback. The contract is deliberately small and has no global
admin, upgrade hook, or floating-point math.

> **Status:** not deployed, not externally audited. Testnet/local use only until
> an audit and deployment runbook exist. See [../SECURITY.md](../SECURITY.md).

---

## 1. Schedule model

A creator funds one schedule per beneficiary and asset. The contract custodies
the escrow until the beneficiary claims or the creator claws back the unvested
balance.

| Field | Type | Meaning |
|---|---|---|
| `id` | `u32` | Sequential schedule identifier. |
| `creator` | `Address` | Funder; may claw back unvested tokens. |
| `beneficiary` | `Address` | Entitled to vested tokens. |
| `token` | `Address` | Stellar asset contract holding escrow. |
| `total_amount` | `i128` | Amount escrowed at creation. |
| `claimed_amount` | `i128` | Cumulative amount transferred to the beneficiary. |
| `start_time` | `u64` | Linear unlock begins here. |
| `cliff_time` | `u64` | Nothing is claimable before this timestamp. |
| `end_time` | `u64` | Full amount is vested at this timestamp. |
| `created_at` | `u64` | Ledger timestamp at creation. |
| `status` | `VestingStatus` | `Active`, `Revoked`, or `Completed`. |
| `revoked_vested` | `i128` | Vested snapshot at clawback (zero unless revoked). |

Creation validates:

- `total_amount > 0`
- `start_time < end_time`
- `start_time <= cliff_time <= end_time`
- `end_time > current ledger timestamp`

`start_time` may be in the past to support retroactive schedules. If the cliff
is also in the past, the accrued portion is immediately claimable.

---

## 2. Vesting math

For an active schedule:

```text
before cliff_time:  vested = 0
at/after end_time:  vested = total_amount
otherwise:          vested = total_amount * (now - start_time)
                                     / (end_time - start_time)
```

The linear term starts at `start_time`, not at the cliff. Consequently the cliff
releases the portion accrued since `start_time` as a lump sum, then tokens unlock
linearly until `end_time`.

Example: `total = 1_000`, `start = 1_000`, `cliff = 2_000`, `end = 6_000`.

| `now` | Elapsed / duration | Vested | Claimable after prior claims |
|---|---|---|---|
| `1_500` | before cliff | `0` | `0` |
| `2_000` | `1_000 / 5_000` | `200` | `200` |
| `3_500` | `2_500 / 5_000` | `500` | `300` after claiming `200` |
| `6_000` | at end | `1_000` | `500` after claiming `500` |

### Integer-only and rounding

All math uses `i128`/`u128` with checked operations — no floating point. The
product `total_amount * elapsed` is computed in `u128` and divided by the
duration, truncating toward zero. Truncation favors the contract (never
over-releases) and the final claim at/after `end_time` releases the remainder.
Invariant: the sum of all claims plus any clawback equals `total_amount`.

If `total_amount * elapsed` would exceed `u128`, the contract returns
`ContractError::ArithmeticOverflow` instead of wrapping.

---

## 3. State machine

```text
            create_vesting
                  │
                  ▼
               Active ──── claim until claimed == total ────► Completed
                  │
              clawback
                  │
                  ▼
               Revoked ─── claim until claimed == revoked_vested ──► Completed
```

- `Active`: normal vesting; `claim` and `clawback` are available.
- `Revoked`: unvested tokens were returned to the creator. The beneficiary can
  still claim up to `revoked_vested`.
- `Completed`: every token owed to the beneficiary has been claimed. Further
  claims return `NothingToClaim`.

A revoked schedule with `revoked_vested == 0` remains `Revoked` and has nothing
left to claim.

---

## 4. Authorization matrix

| Entrypoint | Required signer | Check |
|---|---|---|
| `create_vesting` | `creator` | `creator.require_auth()` |
| `claim` | `beneficiary` | `beneficiary.require_auth()` |
| `clawback` | `creator` | `creator.require_auth()` |
| `get_vesting` | none | read-only |
| `get_vesting_count` | none | read-only |
| `vested_amount` | none | read-only |
| `claimable_amount` | none | read-only |

No entrypoint accepts a caller-supplied actor for an authorization check; the
address is always read from the stored schedule or the creation arguments.

---

## 5. Clawback semantics

`clawback` returns only the **unvested** balance to the creator:

```text
unvested = total_amount - vested(now)
```

It snapshots `revoked_vested = vested(now)` and marks the schedule `Revoked`.
The beneficiary keeps the right to claim the vested snapshot; the creator cannot
touch it. Clawback is rejected when:

- the schedule is not `Active` (`ScheduleNotActive`), including a second
  clawback;
- `unvested <= 0` at/after full vest (`NothingToClawBack`).

Worked example: `total = 1_000`, `start = 1_000`, `cliff = 2_000`,
`end = 6_000`, clawback at `2_500`:

1. `vested = 1_000 * 1_500 / 5_000 = 300`.
2. `unvested = 700` is transferred to the creator.
3. `revoked_vested = 300`; the contract retains `300`.
4. The beneficiary claims `300`; status becomes `Completed`; contract balance is
   zero.

If the beneficiary had already claimed `200` before the clawback, the remaining
claimable amount would be `100`.

---

## 6. Storage and TTL

| Key | Storage | Type | Notes |
|---|---|---|---|
| `DataKey::ScheduleCount` | Instance | `u32` | Monotonic schedule counter. |
| `DataKey::Schedule(id)` | Persistent | `VestingSchedule` | One entry per schedule. |

Every state-changing entrypoint extends the instance TTL (~30 days target,
~29 day threshold). Reading or writing a schedule extends its persistent TTL
(~120 day target, ~90 day threshold). There are no unbounded loops over
schedules and no per-claim bitmap; storage cost scales with schedules, not with
claims.

---

## 7. Events

| Topic | Data payload | Emitted when |
|---|---|---|
| `("vest_new", id)` | `VestingCreated` | A schedule is created and funded. |
| `("vest_clm", id, beneficiary)` | `VestingClaimed` | A beneficiary claims vested tokens. |
| `("vest_back", id, creator)` | `VestingClawedBack` | A creator claws back unvested tokens. |

Payload structs live in `contracts/vesting/src/events.rs` and are
`#[contracttype]`-typed for stable XDR decoding by indexers.

---

## 8. Testing

The suite lives in `contracts/vesting/src/test/` and covers:

- creation validation, multi-schedule isolation, and exact creator auth;
- before cliff, at cliff, linear midpoints, full vest, after end, and rounding
  conservation;
- partial-claim-then-clawback, pre-cliff clawback, full-vest rejection, and
  double clawback;
- beneficiary/creator authorization failures;
- unknown schedule IDs and math overflow.

Run everything with:

```bash
cargo test --workspace
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
```

---

## 9. Limitations

- Not audited; do not custody mainnet funds.
- At most one beneficiary per schedule. Split allocations into multiple
  schedules.
- No on-chain pause, upgrade, or admin rescue. A compromised creator key can
  claw back only unvested funds; a compromised beneficiary key can claim only
  vested funds.
- Token support assumes a Soroban token contract implementing the standard
  `transfer` interface.
- TTL expiry is mitigated by extending on every read/write; long-idle schedules
  should still be touched periodically or documented operationally.
