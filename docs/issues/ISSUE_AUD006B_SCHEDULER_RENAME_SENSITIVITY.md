# [IMPL] AUD-006B: Current R-ALLOC Rename Sensitivity Audit (F19)

**Status:** READY / AMENDED
**Issue Type:** `IMPLEMENTATION`
**Change Class:** `CONTRACT_IMPLEMENTATION` / `NEW_FILE_FAMILY_OR_MODULE`
**Owning Authority:** `RUNTIME_SCHEDULER_SPEC.md` §5, `CANDIDATE_LIFECYCLE_SPEC.md` §6, D-103
**Relationship:** #178 is closed; its lineage receipts are reusable, not a blocker.

---

## 1. Objective

Implement a pure-Rust audit that measures how the declared R-ALLOC ordering,
ascending `sha1(Canon(dispatch_alias))`, changes finite-capital portfolio results
under 100 deterministic semantic aliases. Canonical Expert identity, behavior,
candidate lineage and evaluation remain unchanged.

## 2. Corrected Current State

- `runloop::dispatch_order` implements R-ALLOC for the S4 candidate path.
- `scheduler.rs` owns compute task chunking, not portfolio allocation.
- The finite-capital `usdm_sim` path previously iterated registry order, so it
  must first share the declared R-ALLOC ordering before a portfolio sensitivity
  result is meaningful.
- `BatchWorker`, `RunloopConfig`, and `COMPUTE_SCHEDULING_SPEC §6.2` are not
  applicable interfaces/authority for this work item.

## 3. Required End State

1. Default USD-M simulation uses canonical R-ALLOC dispatch order.
2. An observation seam accepts a bijective canonical-ID to semantic-alias map;
   aliases affect order only.
3. The audit runs one repeated baseline determinism check and exactly 100 alias
   trials without publishing per-trial economic artifacts.
4. It emits only `scheduler_rename_sensitivity.json` after every trial succeeds.
5. It reports terminal-equity min/max/population standard deviation/range,
   delta-to-baseline bounds, order hashes/unique-order count, and explicit slot
   allocation-capture churn over comparable global contention epochs.

## 4. Expected File Surface

```text
v8-core/src/allocation_rename_audit.rs
v8-core/src/usdm_sim.rs
v8-core/src/experts/mod.rs
v8-core/src/main.rs
```

No `scheduler.rs` to `scheduler/mod.rs` conversion is authorized.

## 5. Artifact Contract

The receipt includes schema/generator versions, seed, 100 trials completed,
baseline and per-trial order hashes, unique order count, terminal-equity
statistics, slot-churn numerator/denominator/status, authority hashes,
`portfolio_conditional: true`, and `claim: NO_ECONOMIC_CLAIM`.

## 6. Slot Churn Definition

A contention epoch is `(available_time, symbol)` with at least two emitted
canonical Expert candidates reaching the global allocator. Direction is not in
the key because concurrency, heat and balance capacity are global. Capture churn
is the symmetric difference of baseline and trial admitted-Expert sets divided
by their union, aggregated over comparable epochs. Missing/extra epochs or
different emitted-Expert sets are scope drift and fail closed. With no admitted
capture denominator, churn is `null` with typed
`NOT_IDENTIFIABLE_NO_CAPTURE_CONTENTION`.

## 7. Deterministic Alias Generator

For trial `i` and canonical Expert ordinal `j`, generator v1 uses a stable alias
derived from `semantic-rename-v1/i/j`. Aliases are unique and bijective. The
audit records distinct dispatch-order count; duplicate orders are disclosed,
not silently treated as distinct evidence.

## 8. Verification Gates

1. Default USD-M order equals an independent ascending
   `sha1(Canon(expert_id))` calculation.
2. Alias changes order without changing canonical Expert/evaluator identities.
3. Same request yields byte-identical audit JSON.
4. Exactly 100 trials complete; zero variance still emits a valid artifact.
5. Hand fixtures prove 0% churn and a known admitted-set swap.
6. Any invalid alias, non-finite result, nondeterministic baseline, scope drift,
   or failed trial produces a typed error and no final artifact.
7. Existing USD-M, runloop conformance, and full Rust release gates pass.

## 9. Required Evidence Artifact

- `scheduler_rename_sensitivity.json`

## 10. Non-Goals / Forbidden Scope

- No ranker, scorer, allocation optimization, tie-break policy change, or Expert
  rename in persisted lineage.
- No profitability, promotion, or live-capital claim.

## 11. Normative Traceability

- **R1 — Current-policy measurement:** `RUNTIME_SCHEDULER_SPEC` §5, D-103.
- **R2 — One active exposure and contention:** `CANDIDATE_LIFECYCLE_SPEC` §6.
- **R3 — Monetary metric naming:** D-109; use terminal equity, not an
  unconstrained R/PnL proxy.

## 12. Literature Boundary

`LITERATURE_SUPPORTED`: arXiv:2608.08405 discusses experimental design under
shared strategy crowding and non-independent implementations. It motivates
careful sensitivity design but does not authorize V8's alias generator, churn
formula, scheduler interface, or economic interpretation.

## 13. Mathematical Invariants

- `range = max - min`.
- Population variance uses all 100 trial terminal-equity values.
- `0 <= churn_pct <= 100` when identifiable.
- Baseline and trial economic receipts remain finite and internally reconciled.

## 14. Canonical Failure Semantics

- Repeated baseline mismatch => `NONDETERMINISTIC_DISPATCH`.
- Non-bijective/unknown/missing alias => `INVALID_ALIAS_MAP`.
- Trial/simulation failure => `TRIAL_FAILED`; publish no final artifact.
- Contention-epoch/emitted-population drift => `CONTENTION_SCOPE_DRIFT`.

## 15. Dependency Map

```text
Canonical Experts -> R-ALLOC alias order -> USD-M observation seam
                                            |
                                            v
                         scheduler_rename_sensitivity.json
```

## 16. OPEN_PIN Triggers

STOP rather than infer if measuring churn would require changing Expert
behavior/identity, if portfolio contention cannot be observed directly, or if a
ranker/scorer is proposed as the fix.
