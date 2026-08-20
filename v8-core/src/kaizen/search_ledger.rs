//! Canonical fail-closed search-lineage and multiplicity ledger.
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs, io,
    path::Path,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TrialStatus {
    Registered,
    Evaluated,
    Survived,
    Pruned,
    Falsified,
    ExecutionFailed,
}
impl TrialStatus {
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Survived | Self::Pruned | Self::Falsified | Self::ExecutionFailed
        )
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerformanceSummary {
    pub metric_name: String,
    pub metric_value: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrialEntry {
    pub trial_id: String,
    pub family_id: String,
    pub variant_id: String,
    pub variant_hash: String,
    pub dataset_lineage: String,
    pub objective_metric: String,
    pub parameter_lineage: BTreeMap<String, f64>,
    pub selection_lineage: Vec<String>,
    pub return_series_covariance_ref: Option<String>,
    pub research_choice_id: u64,
    pub evaluation_attempts: u64,
    pub status: TrialStatus,
    pub performance_summary: Option<PerformanceSummary>,
    pub execution_error: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    ImmutableLineageMismatch(String),
    UnknownVariant(String),
    AlreadyFinalized(String),
    InvalidTransition(String),
    SealMismatch(String),
    UnaccountedTrialDebt(String),
}
impl std::fmt::Display for LedgerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for LedgerError {}
#[derive(Debug, Clone, Default)]
pub struct GlobalTrialLedger {
    entries: Vec<TrialEntry>,
    variant_to_entry_idx: HashMap<String, usize>,
    total_evaluation_attempts: u64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchLedgerSummary {
    pub total_trials: usize,
    pub family_trial_counts: BTreeMap<String, usize>,
    pub survived_trials: usize,
    pub pruned_trials: usize,
    pub falsified_trials: usize,
    pub execution_failed_trials: usize,
    pub covariance_available_trials: usize,
    pub ledger_sha1: String,
    pub pbo: Option<f64>,
    pub pbo_status: String,
    pub deflated_sharpe_ratio: Option<f64>,
    pub deflated_sharpe_ratio_status: String,
    pub claim: String,
}
impl GlobalTrialLedger {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn entries(&self) -> &[TrialEntry] {
        &self.entries
    }
    pub fn record_trial(
        &mut self,
        family_id: &str,
        variant_id: &str,
        variant_hash: &str,
        dataset_lineage: &str,
        objective_metric: &str,
        parameter_lineage: HashMap<String, f64>,
        selection_lineage: Vec<String>,
        covariance_ref: Option<&str>,
    ) -> Result<&TrialEntry, LedgerError> {
        let params: BTreeMap<_, _> = parameter_lineage.into_iter().collect();
        if let Some(&idx) = self.variant_to_entry_idx.get(variant_hash) {
            let e = &mut self.entries[idx];
            if e.family_id != family_id
                || e.variant_id != variant_id
                || e.dataset_lineage != dataset_lineage
                || e.objective_metric != objective_metric
                || e.parameter_lineage != params
                || e.selection_lineage != selection_lineage
                || e.return_series_covariance_ref.as_deref() != covariance_ref
            {
                return Err(LedgerError::ImmutableLineageMismatch(variant_hash.into()));
            }
            e.evaluation_attempts += 1;
            self.total_evaluation_attempts += 1;
            return Ok(e);
        }
        let n = self.entries.len() as u64 + 1;
        self.total_evaluation_attempts += 1;
        self.entries.push(TrialEntry {
            trial_id: format!("trial_{n:08}"),
            family_id: family_id.into(),
            variant_id: variant_id.into(),
            variant_hash: variant_hash.into(),
            dataset_lineage: dataset_lineage.into(),
            objective_metric: objective_metric.into(),
            parameter_lineage: params,
            selection_lineage,
            return_series_covariance_ref: covariance_ref.map(str::to_string),
            research_choice_id: n,
            evaluation_attempts: 1,
            status: TrialStatus::Registered,
            performance_summary: None,
            execution_error: None,
        });
        let idx = self.entries.len() - 1;
        self.variant_to_entry_idx.insert(variant_hash.into(), idx);
        Ok(&self.entries[idx])
    }
    fn entry_mut(&mut self, h: &str) -> Result<&mut TrialEntry, LedgerError> {
        let i = *self
            .variant_to_entry_idx
            .get(h)
            .ok_or_else(|| LedgerError::UnknownVariant(h.into()))?;
        Ok(&mut self.entries[i])
    }
    pub fn mark_evaluated(
        &mut self,
        h: &str,
        s: Option<PerformanceSummary>,
    ) -> Result<(), LedgerError> {
        let e = self.entry_mut(h)?;
        if e.status != TrialStatus::Registered {
            return Err(LedgerError::InvalidTransition(h.into()));
        }
        e.status = TrialStatus::Evaluated;
        e.performance_summary = s;
        Ok(())
    }
    pub fn finalize(&mut self, h: &str, status: TrialStatus) -> Result<(), LedgerError> {
        if !status.is_terminal() || status == TrialStatus::ExecutionFailed {
            return Err(LedgerError::InvalidTransition(h.into()));
        }
        let e = self.entry_mut(h)?;
        if e.status.is_terminal() {
            return Err(LedgerError::AlreadyFinalized(h.into()));
        }
        if e.status != TrialStatus::Evaluated {
            return Err(LedgerError::InvalidTransition(h.into()));
        }
        e.status = status;
        Ok(())
    }
    pub fn record_execution_failure(&mut self, h: &str, error: String) -> Result<(), LedgerError> {
        let e = self.entry_mut(h)?;
        if e.status.is_terminal() {
            return Err(LedgerError::AlreadyFinalized(h.into()));
        }
        e.status = TrialStatus::ExecutionFailed;
        e.execution_error = Some(error);
        Ok(())
    }
    pub fn get_by_hash(&self, h: &str) -> Option<&TrialEntry> {
        self.variant_to_entry_idx
            .get(h)
            .and_then(|i| self.entries.get(*i))
    }
    pub fn research_choice_count(&self) -> u64 {
        self.entries.len() as u64
    }
    pub fn evaluation_attempt_count(&self) -> u64 {
        self.total_evaluation_attempts
    }
    fn stable_jsonl(&self) -> Result<String, serde_json::Error> {
        let mut es: Vec<_> = self.entries.iter().collect();
        es.sort_by(|a, b| a.variant_hash.cmp(&b.variant_hash));
        let mut o = String::new();
        for e in es {
            o.push_str(&serde_json::to_string(e)?);
            o.push('\n')
        }
        Ok(o)
    }
    pub fn seal(&self, expected_hashes: &[String]) -> Result<SearchLedgerSummary, LedgerError> {
        let expected: BTreeSet<_> = expected_hashes.iter().cloned().collect();
        if expected.len() != expected_hashes.len() {
            return Err(LedgerError::UnaccountedTrialDebt(
                "duplicate expected hash".into(),
            ));
        }
        let actual: BTreeSet<_> = self
            .entries
            .iter()
            .map(|e| e.variant_hash.clone())
            .collect();
        if actual != expected {
            return Err(LedgerError::UnaccountedTrialDebt(
                "missing or extra trials".into(),
            ));
        }
        if self.entries.iter().any(|e| !e.status.is_terminal()) {
            return Err(LedgerError::UnaccountedTrialDebt(
                "nonterminal trial".into(),
            ));
        }
        let ledger_sha1 = format!(
            "{:x}",
            Sha1::digest(
                self.stable_jsonl()
                    .map_err(|e| LedgerError::SealMismatch(e.to_string()))?
                    .as_bytes()
            )
        );
        let count = |s| self.entries.iter().filter(|e| e.status == s).count();
        let mut family_trial_counts = BTreeMap::new();
        for entry in &self.entries {
            *family_trial_counts
                .entry(entry.family_id.clone())
                .or_insert(0) += 1;
        }
        Ok(SearchLedgerSummary {
            total_trials: self.entries.len(),
            family_trial_counts,
            survived_trials: count(TrialStatus::Survived),
            pruned_trials: count(TrialStatus::Pruned),
            falsified_trials: count(TrialStatus::Falsified),
            execution_failed_trials: count(TrialStatus::ExecutionFailed),
            covariance_available_trials: self
                .entries
                .iter()
                .filter(|e| e.return_series_covariance_ref.is_some())
                .count(),
            ledger_sha1,
            pbo: None,
            pbo_status: "UNCOMPUTED_MISSING_CSCV_PARTITIONS".into(),
            deflated_sharpe_ratio: None,
            deflated_sharpe_ratio_status:
                "UNCOMPUTED_MISSING_RETURN_MATRIX_AND_TRIAL_MOMENTS".into(),
            claim: "NO_ECONOMIC_CLAIM".into(),
        })
    }
    pub fn save_artifacts(
        &self,
        expected: &[String],
        out: &Path,
    ) -> io::Result<SearchLedgerSummary> {
        let s = self
            .seal(expected)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::create_dir_all(out)?;
        let ledger_path = out.join("research_family_ledger.jsonl");
        let summary_path = out.join("multiple_testing.json");
        if ledger_path.exists() || summary_path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "refusing to replace an existing search-ledger artifact pair",
            ));
        }
        let suffix = std::process::id();
        let ledger_tmp = out.join(format!(".research_family_ledger.{suffix}.tmp"));
        let summary_tmp = out.join(format!(".multiple_testing.{suffix}.tmp"));
        let publish = (|| {
            fs::write(&ledger_tmp, self.stable_jsonl().map_err(io::Error::other)?)?;
            fs::write(
                &summary_tmp,
                serde_json::to_string_pretty(&s).map_err(io::Error::other)?,
            )?;
            fs::rename(&ledger_tmp, &ledger_path)?;
            if let Err(error) = fs::rename(&summary_tmp, &summary_path) {
                let _ = fs::remove_file(&ledger_path);
                return Err(error);
            }
            Ok(())
        })();
        if publish.is_err() {
            let _ = fs::remove_file(&ledger_tmp);
            let _ = fs::remove_file(&summary_tmp);
        }
        publish?;
        Ok(s)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn p() -> HashMap<String, f64> {
        HashMap::from([("x".into(), 1.0)])
    }
    #[test]
    fn lifecycle_and_uncomputed_statistics() {
        let mut l = GlobalTrialLedger::new();
        l.record_trial("f", "v", "h", "d", "score", p(), vec![], None)
            .unwrap();
        l.mark_evaluated(
            "h",
            Some(PerformanceSummary {
                metric_name: "score".into(),
                metric_value: 2.0,
            }),
        )
        .unwrap();
        l.finalize("h", TrialStatus::Pruned).unwrap();
        let s = l.seal(&["h".into()]).unwrap();
        assert_eq!(s.family_trial_counts, BTreeMap::from([("f".into(), 1)]));
        assert_eq!(s.pbo, None);
        assert_eq!(s.pbo_status, "UNCOMPUTED_MISSING_CSCV_PARTITIONS");
        assert_eq!(s.claim, "NO_ECONOMIC_CLAIM");
    }
    #[test]
    fn failures_are_retained_and_seal_fails_closed() {
        let mut l = GlobalTrialLedger::new();
        l.record_trial("f", "v", "h", "d", "score", p(), vec![], None)
            .unwrap();
        assert!(l
            .record_trial("f", "v", "h", "other", "score", p(), vec![], None)
            .is_err());
        assert!(matches!(
            l.seal(&["h".into()]),
            Err(LedgerError::UnaccountedTrialDebt(_))
        ));
        l.record_execution_failure("h", "boom".into()).unwrap();
        assert_eq!(l.seal(&["h".into()]).unwrap().execution_failed_trials, 1);
        assert!(matches!(
            l.seal(&["h".into(), "h".into()]),
            Err(LedgerError::UnaccountedTrialDebt(_))
        ));
    }

    #[test]
    fn artifact_bytes_are_stable_for_the_same_sealed_ledger() {
        let mut l = GlobalTrialLedger::new();
        l.record_trial("family_b", "v2", "hash_b", "d", "score", p(), vec![], None)
            .unwrap();
        l.record_execution_failure("hash_b", "boom".into()).unwrap();
        l.record_trial(
            "family_a",
            "v1",
            "hash_a",
            "d",
            "score",
            p(),
            vec![],
            Some("cov"),
        )
            .unwrap();
        l.mark_evaluated("hash_a", None).unwrap();
        l.finalize("hash_a", TrialStatus::Survived).unwrap();
        let expected = vec!["hash_a".into(), "hash_b".into()];
        let base = std::env::temp_dir().join(format!("v8-search-ledger-{}", std::process::id()));
        let first = base.join("first");
        let second = base.join("second");
        l.save_artifacts(&expected, &first).unwrap();
        l.save_artifacts(&expected, &second).unwrap();
        assert_eq!(
            fs::read(first.join("research_family_ledger.jsonl")).unwrap(),
            fs::read(second.join("research_family_ledger.jsonl")).unwrap()
        );
        assert_eq!(
            fs::read(first.join("multiple_testing.json")).unwrap(),
            fs::read(second.join("multiple_testing.json")).unwrap()
        );
        let summary: serde_json::Value =
            serde_json::from_slice(&fs::read(first.join("multiple_testing.json")).unwrap())
                .unwrap();
        assert!(summary["pbo"].is_null());
        assert_eq!(
            summary["pbo_status"],
            "UNCOMPUTED_MISSING_CSCV_PARTITIONS"
        );
        assert!(summary["deflated_sharpe_ratio"].is_null());
        assert_eq!(
            summary["deflated_sharpe_ratio_status"],
            "UNCOMPUTED_MISSING_RETURN_MATRIX_AND_TRIAL_MOMENTS"
        );
        let _ = fs::remove_dir_all(base);
    }
}
