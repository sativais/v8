# [IMPL] Issue #AUD-004B: Complete Research Search Lineage & Multiplicity Ledger (F06)

**Status:** READY / PROPOSED  
**Issue Type:** `IMPLEMENTATION`  
**Change Class:** `CONTRACT_IMPLEMENTATION` / `NEW_FILE_FAMILY_OR_MODULE`  
**Labels:** `type:implementation`, `triage`, `rust`, `P0`, `methodology`  
**Owning Authority:** `TARGET_ORACLE_SPEC.md` §14.1 (Research Choices & Family Boundaries), `HYPOTHESIS_LAB_PROTOCOL.md` §1–4, arXiv:1905.05023 (P003), arXiv:2512.12924 (P011).  
**Relationships:** Composes with #178 (Lineage DAG); #188 consumes the sealed ledger.

---

## 1. Objective
Implement complete research search-lineage tracking in pure Rust (`v8-core/src/kaizen/research_debt.rs`, `search_ledger.rs`), ensuring that every generated variant and every terminal disposition, including evaluator failure, is permanently retained. Multiplicity receipts must refuse rather than fabricate PBO or DSR when their statistical inputs are absent.

---

## 2. Owning Authority
- **Primary Specification:** [`docs/contracts/TARGET_ORACLE_SPEC.md`](docs/contracts/TARGET_ORACLE_SPEC.md) §14.1 (Explicit Research Choice Tracking).
- **Hypothesis Protocol:** [`docs/protocols/HYPOTHESIS_LAB_PROTOCOL.md`](docs/protocols/HYPOTHESIS_LAB_PROTOCOL.md) §1–4 (Search-Family Completeness).
- **Academic Literature:**
  - `P003` (arXiv:1905.05023): *Avoiding Backtesting Overfitting by Covariance-Penalties: an empirical investigation of the ordinary and total least squares cases* (selection bias and covariance-aware penalties; not a PBO formula).
  - `P011` (arXiv:2512.12924): *Interpretable Hypothesis-Driven Trading: A Rigorous Walk-Forward Validation Framework for Market Microstructure Signals* (walk-forward/OOS discipline; not the ledger schema authority).

---

## 3. Change Class
`CONTRACT_IMPLEMENTATION` / `NEW_FILE_FAMILY_OR_MODULE`

---

## 4. Current State
- `v8-core/src/kaizen/research_debt.rs` records choices, numeric parameters, lineage references and replay attempts, but lacks terminal status, performance summary, persistence and an expected-set completeness seal.
- `v8-core/src/evaluation/multiple_testing.rs` is not exported or called. It contains hardcoded family/performance data and invalid surrogate PBO/DSR formulas; it must be deleted, not wired.
- Without a sealed complete-family ledger, any PBO/DSR value is `UNCOMPUTED`, not zero and not an estimate.

---

## 5. Required End State
1. **Complete Family Ledger:**
   - Every candidate exploration records: `research_choice_id`, `family_id`, immutable parameter payload, typed lifecycle (`REGISTERED | EVALUATED | SURVIVED | PRUNED | FALSIFIED | EXECUTION_FAILED`), and an optional honest performance summary.
   - Completeness seals against the exact preregistered/generated variant-hash set; missing, extra, duplicate or nonterminal debt fails closed.
   - Emits `research_family_ledger.jsonl`.
2. **Multiple-Testing Multiplicity Summary:**
   - Derives total/status counts, family dimensions, ledger identity and covariance availability from the sealed ledger.
   - Emits `pbo: null` and `dsr: null` with typed `UNCOMPUTED` status unless complete authorized inputs exist.
   - Emits `multiple_testing.json`.

---

## 6. Expected File / Module Surface
```text
v8-core/src/kaizen/mod.rs
v8-core/src/kaizen/research_debt.rs
v8-core/src/kaizen/search_ledger.rs
v8-core/src/kaizen/adaptive.rs
v8-core/src/main.rs
DELETE v8-core/src/evaluation/multiple_testing.rs
```

---

## 7. Verification Gates
1. `cargo test --manifest-path v8-core/Cargo.toml` passing.
2. Expected-set completeness and terminal conservation checks pass.
3. Evaluator failures remain retained as `EXECUTION_FAILED` debt.
4. JSONL and summary artifacts are byte-stable for the same sealed ledger.
5. PBO/DSR remain typed `UNCOMPUTED` without their required matrices.

---

## 8. Required Evidence Artifacts
- `research_family_ledger.jsonl`
- `multiple_testing.json`

---

## 9. Non-Goals / Forbidden Scope
- Does not modify parameter search ranges during production validation.
- Does not implement adaptive search, PBO, DSR, a ranker, or an economic verdict.

---

## 10. Guards
- [ ] No evaluated parameter variation may be deleted or omitted from the ledger.
- [ ] Multiplicity receipts must use the sealed full family and must not convert missing statistical inputs into a number.

---

## 11. Normative Traceability
- **R1 — Search Family Completeness:** Preserves complete history of search choices.  
  *Authority:* `TARGET_ORACLE_SPEC.md` §14.1; arXiv:1905.05023 §3.

---

## 12. Existing Types / Interfaces to Reuse
- `v8-core::kaizen::research_debt::GlobalTrialLedger`
- `v8-core::kaizen::challenger::ChallengerVariant`
- `v8-core::kaizen::adaptive::SweepEngine`

---

## 13. Mathematical / Semantic Invariants
- **I1 — Expected-set equality:** ledger variant hashes equal the exact generated/preregistered hash set.
- **I2 — Terminal conservation:** $N_{\text{total}} = N_{\text{survived}} + N_{\text{pruned}} + N_{\text{falsified}} + N_{\text{execution\_failed}}$ after sealing.

---

## 14. Canonical Failure Semantics
- Incomplete/extra/duplicate/nonterminal accounting $\implies$ fail-closed `UnaccountedTrialDebt` and no sealed artifact.
- Missing valid PBO/DSR inputs $\implies$ `null / UNCOMPUTED`, never a surrogate formula.

---

## 15. Dependency Map
```text
Challenger Engine / Sweep Engine
               │
               ▼
   [Research Family Ledger] ──► research_family_ledger.jsonl
               │
               ▼
   [Sealed Multiplicity Receipt] ──► multiple_testing.json
```

---

## 16. Ambiguity / OPEN_PIN Triggers
- If parameter ranges change dynamically during evaluation without generating a new `family_id`, STOP and open OPEN_PIN.
- If valid PBO/DSR inputs or formulas are not owned by a narrower contract, STOP rather than infer them.
