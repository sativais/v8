# Research Search-Lineage and Multiplicity Audit

**Date:** 2026-08-21
**Scope:** Issue #187 / AUD-004B, Rust Kaizen research-debt and multiplicity surfaces
**Economic authority:** `NO_ECONOMIC_CLAIM`

## 1. Question and evidence boundary

Can V8 account for every research choice that consumed trial debt, including
discarded or failed variants, without fabricating Probability of Backtest
Overfitting (PBO) or Deflated Sharpe Ratio (DSR) evidence?

`LOCKED_INVARIANT`: engineering completeness is not statistical validation.
A ledger can prove that declared trials were retained; it cannot manufacture the
aligned return matrix, CSCV partitions, selection rule, covariance inputs, or
moment estimates required by a valid PBO/DSR calculation.

## 2. Repository findings

`PROJECT_EVIDENCE_SUPPORTED`: `kaizen::research_debt::GlobalTrialLedger`
records research-choice identity, parameter payload, lineage references and
replay attempts. Before D-119 it did not carry terminal evaluation status,
performance summary, deterministic persistence, or a completeness seal against
the preregistered variant-hash set.

`PROJECT_EVIDENCE_SUPPORTED`: tracked
`evaluation/multiple_testing.rs` was absent from the Rust module graph and had no
caller. It contained hardcoded family parameters and performance summaries. It
also labelled `(pruned + falsified) / total` as PBO and
`1 / (1 + ln(total))` as DSR. Those expressions are not authorized PBO or DSR
estimators. D-119 removes this dead surface instead of wiring fabricated
statistics into the evidence plane.

## 3. Literature verification

`LITERATURE_SUPPORTED`: Koshiyama and Firoozye describe backtest overfitting as
a parameter-selection problem and propose covariance-penalty corrections that
depend on the number of parameters and observations [1]. This supports retaining
complete search context and covariance-aware analysis. It does not ratify the
deleted hardcoded PBO/DSR formulas.

`LITERATURE_SUPPORTED`: Deep, Deep, and Lamptey present an interpretable,
walk-forward framework with strict information-set discipline and independent
test periods [2]. This supports hypothesis traceability and honest OOS
validation. Its abstract does not define V8's trial-conservation schema or
authorize a numeric PBO/DSR value without the required statistical inputs.

## 4. D-119 disposition

`PROVISIONAL_DECISION`: the existing `GlobalTrialLedger` remains the single
research-choice authority. Each generated variant is registered before
evaluation with immutable objective-metric lineage and reaches one typed
terminal state, including evaluator failure.
Completeness is sealed against the exact expected variant-hash set; missing,
extra, duplicate, or nonterminal debt fails closed.

`PROJECT_EVIDENCE_SUPPORTED`: deterministic `research_family_ledger.jsonl` and
`multiple_testing.json` are implementation receipts, not economic evidence. The
multiplicity summary derives counts and lineage from the sealed ledger. PBO and
DSR remain `null` with typed `UNCOMPUTED` status until their full input contracts
exist. Every receipt retains `NO_ECONOMIC_CLAIM`.

## 5. Non-claims

This audit does not support profitability, live trading, a promoted hypothesis,
validated execution, or a numeric PBO/DSR result. No frozen OOS dataset was
opened.

## References

1. A. Koshiyama and N. Firoozye, “Avoiding Backtesting Overfitting by
   Covariance-Penalties: an empirical investigation of the ordinary and total
   least squares cases,” arXiv:1905.05023, 2019.
   https://arxiv.org/abs/1905.05023
2. G. Deep, A. Deep, and W. Lamptey, “Interpretable Hypothesis-Driven Trading:
   A Rigorous Walk-Forward Validation Framework for Market Microstructure
   Signals,” arXiv:2512.12924, 2025.
   https://arxiv.org/abs/2512.12924
