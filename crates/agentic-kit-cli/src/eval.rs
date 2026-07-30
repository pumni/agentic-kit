use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EvalCorpus {
    pub version: u32,
    pub fixtures: BTreeMap<String, Fixture>,
    pub tasks: Vec<EvalTask>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub path: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvalTask {
    pub id: String,
    pub fixture: String,
    pub category: String,
    pub objective: String,
    pub acceptance_checks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ObservationSet {
    pub version: u32,
    pub observations: Vec<Observation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Observation {
    pub task_id: String,
    pub profile: EvalProfile,
    pub accepted: bool,
    pub duration_ms: u64,
    pub human_interventions: u32,
    pub rework_count: u32,
    pub escaped_defects: u32,
    pub false_positive_findings: u32,
    pub unverified_claims: u32,
    #[serde(default)]
    pub tokens: Option<u64>,
    #[serde(default)]
    pub cost_microusd: Option<u64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum EvalProfile {
    NativeToolOnly,
    NativePlusAgents,
    NativePlusKitCore,
    NativePlusKitPack,
}

impl EvalProfile {
    pub const ALL: [Self; 4] = [
        Self::NativeToolOnly,
        Self::NativePlusAgents,
        Self::NativePlusKitCore,
        Self::NativePlusKitPack,
    ];
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EvalReport {
    pub schema_version: u32,
    pub corpus_version: u32,
    pub profiles: BTreeMap<EvalProfile, ProfileMetrics>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileMetrics {
    pub tasks: usize,
    pub accepted_change_rate: f64,
    pub average_duration_ms: u64,
    pub human_interventions: u64,
    pub rework_count: u64,
    pub escaped_defects: u64,
    pub false_positive_findings: u64,
    pub unverified_claims: u64,
    pub tokens: Option<u64>,
    pub cost_microusd: Option<u64>,
}

pub fn load_corpus(path: &Path) -> Result<EvalCorpus, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let corpus: EvalCorpus = serde_yaml_ng::from_slice(&bytes)
        .map_err(|error| format!("invalid eval corpus {}: {error}", path.display()))?;
    validate_corpus(&corpus)?;
    Ok(corpus)
}

pub fn load_observations(path: &Path) -> Result<ObservationSet, String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_yaml_ng::from_slice(&bytes)
        .map_err(|error| format!("invalid observations {}: {error}", path.display()))
}

pub fn validate_corpus(corpus: &EvalCorpus) -> Result<(), String> {
    if corpus.version != 1 {
        return Err(format!(
            "unsupported eval corpus version {}; expected 1",
            corpus.version
        ));
    }
    if corpus.fixtures.is_empty() || corpus.tasks.is_empty() {
        return Err("eval corpus requires fixtures and tasks".into());
    }
    let mut ids = BTreeSet::new();
    for task in &corpus.tasks {
        if !ids.insert(&task.id) {
            return Err(format!("duplicate eval task {:?}", task.id));
        }
        if !corpus.fixtures.contains_key(&task.fixture) {
            return Err(format!(
                "task {:?} references unknown fixture {:?}",
                task.id, task.fixture
            ));
        }
        if task.acceptance_checks.is_empty() {
            return Err(format!("task {:?} has no acceptance checks", task.id));
        }
        if task.objective.trim().is_empty() {
            return Err(format!("task {:?} has no objective", task.id));
        }
    }
    Ok(())
}

pub fn validate_fixture_paths(corpus: &EvalCorpus, root: &Path) -> Result<(), String> {
    for (id, fixture) in &corpus.fixtures {
        let relative = Path::new(&fixture.path);
        if relative.is_absolute()
            || relative.components().any(|component| {
                matches!(
                    component,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
        {
            return Err(format!(
                "fixture {id:?} path must stay inside the repository"
            ));
        }
        let marker = root.join(relative).join("fixture.yaml");
        if !marker.is_file() {
            return Err(format!("fixture {id:?} is missing {}", marker.display()));
        }
    }
    Ok(())
}

pub fn compare(corpus: &EvalCorpus, set: &ObservationSet) -> Result<EvalReport, String> {
    validate_corpus(corpus)?;
    if set.version != 1 {
        return Err(format!(
            "unsupported observation version {}; expected 1",
            set.version
        ));
    }
    let task_ids: BTreeSet<_> = corpus.tasks.iter().map(|task| task.id.as_str()).collect();
    let mut matrix = BTreeMap::new();
    for observation in &set.observations {
        if !task_ids.contains(observation.task_id.as_str()) {
            return Err(format!(
                "observation references unknown task {:?}",
                observation.task_id
            ));
        }
        if matrix
            .insert(
                (observation.task_id.as_str(), observation.profile),
                observation,
            )
            .is_some()
        {
            return Err(format!(
                "duplicate observation for task {:?} and profile {:?}",
                observation.task_id, observation.profile
            ));
        }
    }
    for task in &corpus.tasks {
        for profile in EvalProfile::ALL {
            if !matrix.contains_key(&(task.id.as_str(), profile)) {
                return Err(format!(
                    "missing observation for task {:?} and profile {:?}",
                    task.id, profile
                ));
            }
        }
    }

    let mut profiles = BTreeMap::new();
    for profile in EvalProfile::ALL {
        let rows: Vec<_> = set
            .observations
            .iter()
            .filter(|observation| observation.profile == profile)
            .collect();
        let tasks = rows.len();
        let accepted = rows.iter().filter(|row| row.accepted).count();
        profiles.insert(
            profile,
            ProfileMetrics {
                tasks,
                accepted_change_rate: accepted as f64 / tasks as f64,
                average_duration_ms: rows.iter().map(|row| row.duration_ms).sum::<u64>()
                    / tasks as u64,
                human_interventions: rows
                    .iter()
                    .map(|row| u64::from(row.human_interventions))
                    .sum(),
                rework_count: rows.iter().map(|row| u64::from(row.rework_count)).sum(),
                escaped_defects: rows.iter().map(|row| u64::from(row.escaped_defects)).sum(),
                false_positive_findings: rows
                    .iter()
                    .map(|row| u64::from(row.false_positive_findings))
                    .sum(),
                unverified_claims: rows
                    .iter()
                    .map(|row| u64::from(row.unverified_claims))
                    .sum(),
                tokens: optional_sum(rows.iter().map(|row| row.tokens)),
                cost_microusd: optional_sum(rows.iter().map(|row| row.cost_microusd)),
            },
        );
    }
    Ok(EvalReport {
        schema_version: 1,
        corpus_version: corpus.version,
        profiles,
    })
}

fn optional_sum(mut values: impl Iterator<Item = Option<u64>>) -> Option<u64> {
    values.try_fold(0, |total, value| Some(total + value?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corpus() -> EvalCorpus {
        EvalCorpus {
            version: 1,
            fixtures: BTreeMap::from([(
                "rust".into(),
                Fixture {
                    path: "fixtures/rust".into(),
                    kind: "rust".into(),
                },
            )]),
            tasks: vec![EvalTask {
                id: "BUG-1".into(),
                fixture: "rust".into(),
                category: "small-bug".into(),
                objective: "Fix the regression.".into(),
                acceptance_checks: vec!["unit".into()],
            }],
        }
    }

    fn observation(profile: EvalProfile) -> Observation {
        Observation {
            task_id: "BUG-1".into(),
            profile,
            accepted: true,
            duration_ms: 100,
            human_interventions: 0,
            rework_count: 0,
            escaped_defects: 0,
            false_positive_findings: 0,
            unverified_claims: 0,
            tokens: Some(10),
            cost_microusd: Some(20),
        }
    }

    #[test]
    fn comparison_requires_complete_four_profile_matrix() {
        let error = compare(
            &corpus(),
            &ObservationSet {
                version: 1,
                observations: vec![observation(EvalProfile::NativeToolOnly)],
            },
        )
        .unwrap_err();
        assert!(error.contains("missing observation"));
    }

    #[test]
    fn comparison_aggregates_all_profiles() {
        let report = compare(
            &corpus(),
            &ObservationSet {
                version: 1,
                observations: EvalProfile::ALL.into_iter().map(observation).collect(),
            },
        )
        .unwrap();
        assert_eq!(report.profiles.len(), 4);
        assert!(report.profiles[&EvalProfile::NativePlusKitCore].accepted_change_rate == 1.0);
    }

    #[test]
    fn fixture_paths_cannot_escape_repository() {
        let mut corpus = corpus();
        corpus.fixtures.get_mut("rust").unwrap().path = "../outside".into();
        assert!(validate_fixture_paths(&corpus, Path::new(".")).is_err());
    }
}
