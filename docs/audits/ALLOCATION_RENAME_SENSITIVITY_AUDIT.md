# Allocation Rename-Sensitivity Audit

**Date:** 2026-08-21
**Scope:** Issue #190 / AUD-006B, declared R-ALLOC order and finite-capital observation
**Economic authority:** `NO_ECONOMIC_CLAIM`

## 1. Audit question

Does the current deterministic exposure-slot order change finite-capital
terminal equity or slot capture when Expert identifiers are replaced only for
dispatch hashing while canonical Expert behavior and lineage remain fixed?

`LOCKED_INVARIANT`: this is a sensitivity measurement of a declared baseline,
not a search for a better ordering and not evidence for a ranker.

## 2. Repository findings

`PROJECT_EVIDENCE_SUPPORTED`: R-ALLOC is defined by
`RUNTIME_SCHEDULER_SPEC` §5, `CANDIDATE_LIFECYCLE_SPEC` §6 and D-103 as
ascending `sha1(Canon(expert_id))`. `runloop.rs` implements that rule.

`PROJECT_EVIDENCE_SUPPORTED`: before D-120, `usdm_sim.rs` iterated the Expert
registry's table order. Therefore the issue's original claim that full
finite-capital simulation already exercised R-ALLOC was false. The compute
`scheduler.rs` surface owns task chunking and is not the allocation policy.

## 3. Literature boundary

`LITERATURE_SUPPORTED`: Rodriguez Dominguez and Noguer i Alonso analyze
experimental designs for strategy capacity when parallel implementations are
not independent and shared positioning can confound comparisons [1]. This
supports explicit experimental units and disclosed sensitivity conditions.

`DESIGN_INFERENCE`: that paper does not define V8's semantic-alias generator,
dispatch hash, contention key, churn metric, simulator seam, or economic
authority. Those are project contracts and must be tested locally.

## 4. D-120 disposition

`PROVISIONAL_DECISION`: the default USD-M simulator uses the same canonical
R-ALLOC order as the candidate path. An audit-only observation seam may replace
only the dispatch hash alias; evaluator lookup, canonical Expert ID, candidate
identity and cashflow lineage remain unchanged.

The audit executes a repeated baseline determinism check and 100 versioned,
deterministic semantic-alias trials. It reports terminal-equity distribution,
delta-to-baseline bounds, dispatch-order identities and admitted-set churn over
comparable global allocation epochs. Any failed trial or emitted-population
drift prevents final publication.

## 5. Interpretation boundary

`PROJECT_EVIDENCE_SUPPORTED`: `scheduler_rename_sensitivity.json` is an
engineering audit receipt with `portfolio_conditional: true` and
`NO_ECONOMIC_CLAIM`. Zero or nonzero variance does not prove profitability,
optimal allocation, execution validity, or promotion readiness. No live capital
or frozen OOS data is authorized by this audit.

## Reference

1. A. Rodriguez Dominguez and M. Noguer i Alonso, “Robustness or Crowding:
   Experimental Design for Trading Strategy Capacity,” arXiv:2608.08405, 2026.
   https://arxiv.org/abs/2608.08405
