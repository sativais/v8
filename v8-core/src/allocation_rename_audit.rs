use crate::experts::allocation_alias_hash;
use crate::usdm_sim::{
    run_simulation_observed, ContentionSlot, SimulationObservation, UsdmSimParams,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const TRIALS: usize = 100;
const CLAIM: &str = "NO_ECONOMIC_CLAIM";

#[derive(Debug, Serialize)]
struct TrialReceipt {
    trial: usize,
    alias_order_hash: String,
    terminal_equity_usdt: f64,
    allocation_capture_trace_hash: String,
}

#[derive(Debug, Serialize)]
struct ContentionEvidence {
    status: &'static str,
    baseline_contention_slots: usize,
    baseline_allocation_capture_trace: Vec<String>,
    allocation_capture_churn_pct: Option<f64>,
    changed_capture_memberships: usize,
    total_admitted_union_memberships: usize,
}

#[derive(Debug, PartialEq)]
struct ChurnMetrics {
    changed: usize,
    comparable: usize,
    pct: Option<f64>,
}

#[derive(Debug, Serialize)]
struct RenameSensitivityArtifact {
    schema_version: &'static str,
    generator_version: &'static str,
    alias_generator_seed_version: &'static str,
    evidence_label: &'static str,
    economic_verdict: &'static str,
    claim: &'static str,
    interpretation: &'static str,
    portfolio_conditional: bool,
    venue_contract_hash: String,
    baseline_order_hash: String,
    baseline_terminal_equity_usdt: f64,
    trial_count: usize,
    trials_completed: usize,
    terminal_equity_min_usdt: f64,
    terminal_equity_max_usdt: f64,
    terminal_equity_population_std_usdt: f64,
    terminal_equity_range_usdt: f64,
    delta_to_baseline_min_usdt: f64,
    delta_to_baseline_max_usdt: f64,
    alias_order_unique_count: usize,
    contention: ContentionEvidence,
    trials: Vec<TrialReceipt>,
}

fn ordered_ids(ids: &[String], trial: Option<usize>) -> Vec<String> {
    let mut keyed: Vec<(String, String)> = ids
        .iter()
        .enumerate()
        .map(|(ordinal, id)| {
            let semantic_alias = match trial {
                Some(n) => format!("semantic-rename-v1/{n:03}/{ordinal:03}"),
                None => id.clone(),
            };
            (allocation_alias_hash(&semantic_alias), id.clone())
        })
        .collect();
    keyed.sort();
    keyed.into_iter().map(|(_, id)| id).collect()
}

fn trace_hash(values: &[String]) -> String {
    allocation_alias_hash(&values.join("\n"))
}

fn contention_slots(observation: &SimulationObservation) -> BTreeMap<String, ContentionSlot> {
    observation
        .contention
        .iter()
        .filter(|(_, slot)| slot.emitted_experts.len() >= 2)
        .map(|(key, slot)| (key.clone(), slot.clone()))
        .collect()
}

fn churn_metrics(
    baseline: &BTreeMap<String, ContentionSlot>,
    trials: &[BTreeMap<String, ContentionSlot>],
) -> Result<ChurnMetrics, String> {
    if trials.is_empty() {
        return Ok(ChurnMetrics { changed: 0, comparable: 0, pct: None });
    }
    if baseline.is_empty() {
        if trials.iter().any(|trace| !trace.is_empty()) {
            return Err(
                "CONTENTION_SCOPE_DRIFT: alias trial introduced contention absent from baseline"
                    .to_string(),
            );
        }
        return Ok(ChurnMetrics { changed: 0, comparable: 0, pct: None });
    }
    let mut changed = 0usize;
    let mut comparable = 0usize;
    for trace in trials {
        if baseline.keys().ne(trace.keys()) {
            return Err("CONTENTION_SCOPE_DRIFT: contention key sets differ".to_string());
        }
        for (key, left) in baseline {
            let right = &trace[key];
            if left.emitted_experts != right.emitted_experts {
                return Err(format!(
                    "CONTENTION_SCOPE_DRIFT: emitted set differs at {key}"
                ));
            }
            let union = left.admitted_experts.union(&right.admitted_experts).count();
            if union > 0 {
                comparable += union;
                changed += left.admitted_experts.symmetric_difference(&right.admitted_experts).count();
            }
        }
    }
    Ok(ChurnMetrics {
        changed,
        comparable,
        pct: (comparable > 0).then_some(changed as f64 * 100.0 / comparable as f64),
    })
}

fn audit(params: &UsdmSimParams) -> Result<RenameSensitivityArtifact, String> {
    if !params.initial_balance.is_finite() || params.initial_balance <= 0.0 {
        return Err("INVALID_REQUEST: initial_balance must be finite and positive".to_string());
    }
    if !params.risk_fraction.is_finite() || !(0.0 < params.risk_fraction && params.risk_fraction <= 1.0) {
        return Err("INVALID_REQUEST: risk_fraction must be finite in (0,1]".to_string());
    }
    if !params.max_heat.is_finite() || !(0.0 < params.max_heat && params.max_heat <= 1.0) {
        return Err("INVALID_REQUEST: max_heat must be finite in (0,1]".to_string());
    }
    if params.leverage == 0 || params.max_concurrency == 0 {
        return Err("INVALID_REQUEST: leverage and max_concurrency must be positive".to_string());
    }
    let ids: Vec<String> = crate::experts::registry_rows()
        .into_iter()
        .filter(|(id, ported)| {
            *ported
                && params
                    .enabled_experts
                    .as_ref()
                    .map_or(true, |enabled| enabled.iter().any(|item| item == id))
        })
        .map(|(id, _)| id.to_string())
        .collect();
    if ids.is_empty() {
        return Err("no enabled, ported experts for rename audit".to_string());
    }

    let baseline_order = ordered_ids(&ids, None);
    let (baseline, baseline_observation) = run_simulation_observed(params, &baseline_order)?;
    if !baseline.terminal_equity_usdt.is_finite() {
        return Err("NON_FINITE_METRIC: baseline terminal equity is not finite".to_string());
    }
    let (rerun, rerun_observation) = run_simulation_observed(params, &baseline_order)?;
    if baseline.terminal_equity_usdt.to_bits() != rerun.terminal_equity_usdt.to_bits()
        || baseline_observation.contention != rerun_observation.contention
    {
        return Err("NON_DETERMINISTIC_DISPATCH: identical baseline runs diverged".to_string());
    }

    let mut receipts = Vec::with_capacity(TRIALS);
    let mut contention_traces = Vec::with_capacity(TRIALS);
    let mut unique_orders = BTreeSet::new();
    for trial in 0..TRIALS {
        let order = ordered_ids(&ids, Some(trial));
        let order_hash = trace_hash(&order);
        unique_orders.insert(order_hash.clone());
        let (receipt, observation) = run_simulation_observed(params, &order)
            .map_err(|error| format!("TRIAL_EXECUTION_FAILED[{trial}]: {error}"))?;
        let trial_contention = contention_slots(&observation);
        let capture_rows: Vec<String> = trial_contention
            .iter()
            .map(|(key, slot)| {
                format!("{key}|{}", slot.admitted_experts.iter().cloned().collect::<Vec<_>>().join(","))
            })
            .collect();
        let capture_hash = trace_hash(&capture_rows);
        contention_traces.push(trial_contention);
        receipts.push(TrialReceipt {
            trial,
            alias_order_hash: order_hash,
            terminal_equity_usdt: receipt.terminal_equity_usdt,
            allocation_capture_trace_hash: capture_hash,
        });
    }

    let equities: Vec<f64> = receipts
        .iter()
        .map(|row| row.terminal_equity_usdt)
        .collect();
    if equities.iter().any(|value| !value.is_finite()) {
        return Err("NON_FINITE_METRIC: terminal equity is not finite".to_string());
    }
    let min = equities.iter().copied().fold(f64::INFINITY, f64::min);
    let max = equities.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mean = equities.iter().sum::<f64>() / equities.len() as f64;
    let std = (equities
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / equities.len() as f64)
        .sqrt();
    let range = max - min;
    let delta_min = min - baseline.terminal_equity_usdt;
    let delta_max = max - baseline.terminal_equity_usdt;
    if !std.is_finite() || !range.is_finite() || !delta_min.is_finite() || !delta_max.is_finite() {
        return Err("NON_FINITE_METRIC: derived sensitivity metric is not finite".to_string());
    }
    let baseline_contention = contention_slots(&baseline_observation);
    let churn = churn_metrics(&baseline_contention, &contention_traces)?;
    let baseline_capture_trace: Vec<String> = baseline_contention
        .iter()
        .map(|(key, slot)| {
            format!("{key}|{}", slot.admitted_experts.iter().cloned().collect::<Vec<_>>().join(","))
        })
        .collect();

    Ok(RenameSensitivityArtifact {
        schema_version: "scheduler-rename-sensitivity-v1",
        generator_version: "allocation-rename-audit-v1",
        alias_generator_seed_version: "semantic-rename-v1",
        evidence_label: "PROJECT_EVIDENCE_SUPPORTED",
        economic_verdict: "NO_ECONOMIC_CLAIM",
        claim: CLAIM,
        interpretation: "PORTFOLIO_CONDITIONAL_RENAME_SENSITIVITY_ONLY",
        portfolio_conditional: true,
        venue_contract_hash: baseline.venue_contract_hash.clone(),
        baseline_order_hash: trace_hash(&baseline_order),
        baseline_terminal_equity_usdt: baseline.terminal_equity_usdt,
        trial_count: TRIALS,
        trials_completed: receipts.len(),
        terminal_equity_min_usdt: min,
        terminal_equity_max_usdt: max,
        terminal_equity_population_std_usdt: std,
        terminal_equity_range_usdt: range,
        delta_to_baseline_min_usdt: delta_min,
        delta_to_baseline_max_usdt: delta_max,
        alias_order_unique_count: unique_orders.len(),
        contention: ContentionEvidence {
            status: if !baseline_contention.is_empty() && churn.comparable > 0 {
                "IDENTIFIED"
            } else {
                "NOT_IDENTIFIABLE_NO_CAPTURE_CONTENTION"
            },
            baseline_contention_slots: baseline_contention.len(),
            baseline_allocation_capture_trace: baseline_capture_trace,
            allocation_capture_churn_pct: churn.pct,
            changed_capture_memberships: churn.changed,
            total_admitted_union_memberships: churn.comparable,
        },
        trials: receipts,
    })
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if path.exists() {
        return Err("OUTPUT_EXISTS: refusing to overwrite prior artifact".to_string());
    }
    let parent = path
        .parent()
        .ok_or_else(|| "output path has no parent".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, bytes).map_err(|e| e.to_string())?;
    if let Err(error) = std::fs::hard_link(&temporary, path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error.to_string());
    }
    if let Err(error) = std::fs::remove_file(&temporary) {
        let _ = std::fs::remove_file(path);
        return Err(error.to_string());
    }
    Ok(())
}

pub fn run_cli(args: &[String]) -> i32 {
    if args.len() != 2 {
        eprintln!("usage: v8-core allocation-rename-audit <request.json> <out-dir>");
        return 2;
    }
    let final_path = PathBuf::from(&args[1]).join("scheduler_rename_sensitivity.json");
    if final_path.exists() {
        eprintln!(
            "allocation rename audit failed: OUTPUT_EXISTS: refusing to overwrite prior artifact"
        );
        return 1;
    }
    let request = match std::fs::read(&args[0])
        .map_err(|e| e.to_string())
        .and_then(|bytes| {
            serde_json::from_slice::<UsdmSimParams>(&bytes).map_err(|e| e.to_string())
        }) {
        Ok(request) => request,
        Err(error) => {
            eprintln!("allocation rename audit request failed: {error}");
            return 1;
        }
    };
    match audit(&request).and_then(|artifact| {
        let bytes = serde_json::to_vec_pretty(&artifact).map_err(|e| e.to_string())?;
        write_atomic(&final_path, &bytes)
    }) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("allocation rename audit failed: {error}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn slot(emitted: &[&str], admitted: &[&str]) -> ContentionSlot {
        ContentionSlot {
            emitted_experts: emitted.iter().map(|id| (*id).to_string()).collect(),
            admitted_experts: admitted.iter().map(|id| (*id).to_string()).collect(),
        }
    }

    #[test]
    fn semantic_alias_orders_are_deterministic_and_distinct() {
        let ids = vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()];
        assert_eq!(ordered_ids(&ids, Some(7)), ordered_ids(&ids, Some(7)));
        let unique: BTreeSet<_> = (0..20)
            .map(|trial| ordered_ids(&ids, Some(trial)))
            .collect();
        assert!(unique.len() > 1);
    }

    #[test]
    fn allocation_hash_matches_canonical_string_digest() {
        let mut canonical = crate::hash::Canon::new();
        canonical.push_str("expert-alpha");
        assert_eq!(
            allocation_alias_hash("expert-alpha"),
            canonical.finish_sha1_hex()
        );
    }

    #[test]
    fn artifact_claim_is_non_economic() {
        assert_eq!(CLAIM, "NO_ECONOMIC_CLAIM");
    }

    #[test]
    fn contention_churn_handles_equal_swap_and_scope_drift() {
        let baseline = BTreeMap::from([("1|BTCUSDT".to_string(), slot(&["a", "b"], &["a"]))]);
        assert_eq!(
            churn_metrics(&baseline, &[baseline.clone()]).unwrap(),
            ChurnMetrics { changed: 0, comparable: 1, pct: Some(0.0) }
        );
        let swapped = BTreeMap::from([("1|BTCUSDT".to_string(), slot(&["a", "b"], &["b"]))]);
        assert_eq!(churn_metrics(&baseline, &[swapped]).unwrap(), ChurnMetrics {
            changed: 2, comparable: 2, pct: Some(100.0)
        });
        let drifted = BTreeMap::from([("1|BTCUSDT".to_string(), slot(&["a", "c"], &["a"]))]);
        assert!(churn_metrics(&baseline, &[drifted])
            .unwrap_err()
            .starts_with("CONTENTION_SCOPE_DRIFT"));
    }

    #[test]
    fn no_contention_is_not_identifiable() {
        let observation = SimulationObservation {
            contention: BTreeMap::from([("1|BTCUSDT".to_string(), slot(&["long", "short"], &[]))]),
        };
        assert_eq!(contention_slots(&observation).len(), 1);
        assert_eq!(
            churn_metrics(&BTreeMap::new(), &[BTreeMap::new()]).unwrap(),
            ChurnMetrics { changed: 0, comparable: 0, pct: None }
        );
        let introduced = BTreeMap::from([(
            "1|BTCUSDT".to_string(),
            slot(&["long", "short"], &["long"]),
        )]);
        assert!(churn_metrics(&BTreeMap::new(), &[introduced])
            .unwrap_err()
            .starts_with("CONTENTION_SCOPE_DRIFT"));
    }

    #[test]
    fn failed_publish_preserves_existing_artifact() {
        let dir = std::env::temp_dir().join("v8-rename-audit-publish-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("scheduler_rename_sensitivity.json");
        std::fs::write(&path, b"prior").unwrap();
        assert!(write_atomic(&path, b"new")
            .unwrap_err()
            .starts_with("OUTPUT_EXISTS"));
        assert_eq!(std::fs::read(&path).unwrap(), b"prior");
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir(dir);
    }
}
