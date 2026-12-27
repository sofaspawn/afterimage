use crate::{
    fixture,
    snapshot::{Manifest, Snapshot},
};
use serde::Serialize;
use std::{
    fs,
    io::{self, Write},
    path::Path,
    time::Instant,
};

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub enum Intervention {
    Clean,
    Exposed,
    Remove(String),
    Restore(String),
    Manual(String),
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum Grade {
    Pass,
    Fail,
    Error,
}

#[derive(Serialize)]
pub struct Trial {
    pub id: usize,
    pub intervention: Intervention,
    pub starting_manifest: Option<Manifest>,
    pub grade: Grade,
    pub explanation: String,
    pub elapsed_us: u128,
}

#[derive(Serialize)]
pub struct Report {
    schema_version: u32,
    fixture_version: &'static str,
    pub before: Manifest,
    pub exposed: Manifest,
    pub trials: Vec<Trial>,
}

pub struct Investigation {
    root: tempfile::TempDir,
    residue: Snapshot,
    pub report: Report,
}

impl Investigation {
    pub fn run() -> io::Result<Self> {
        Self::with_worker(fixture::task_b)
    }
    fn with_worker(worker: Worker) -> io::Result<Self> {
        let root = tempfile::tempdir()?;
        let shared = root.path().join("shared");
        let evidence = root.path().join("evidence");
        fs::create_dir(&evidence)?;
        fs::create_dir(&shared)?;
        let clean = Snapshot::capture(&shared)?;
        fixture::task_a(&shared)?;
        let residue = Snapshot::capture(&shared)?;
        let report = Report {
            schema_version: 1,
            fixture_version: "synthetic-square-lookup-v1",
            before: clean.manifest(),
            exposed: residue.manifest(),
            trials: vec![],
        };
        fs::write(
            evidence.join("before.json"),
            serde_json::to_vec(&report.before)?,
        )?;
        fs::write(
            evidence.join("exposed.json"),
            serde_json::to_vec(&report.exposed)?,
        )?;
        let mut run = Self {
            root,
            residue,
            report,
        };
        run.record(Intervention::Clean, &clean, worker);
        run.record(Intervention::Exposed, &run.residue.clone(), worker);
        let mut failed = vec![];
        for name in run.report.added() {
            let removed = run.residue.without(&name)?;
            if run.record(Intervention::Remove(name.clone()), &removed, worker) == Grade::Fail {
                failed.push((name, removed));
            }
        }
        for (name, mut removed) in failed {
            removed.restore(&run.residue, &name)?;
            run.record(Intervention::Restore(name), &removed, worker);
        }
        Ok(run)
    }

    pub fn rerun(&mut self, name: &str) -> io::Result<()> {
        let removed = self.residue.without(name)?;
        self.record(Intervention::Manual(name.into()), &removed, fixture::task_b);
        Ok(())
    }

    fn record(&mut self, intervention: Intervention, start: &Snapshot, worker: Worker) -> Grade {
        let timer = Instant::now();
        let mut starting_manifest = None;
        let mut execute = || -> io::Result<(bool, String)> {
            let trial = tempfile::tempdir_in(self.root.path())?;
            let shared = trial.path().join("shared");
            let workspace = trial.path().join("workspace");
            fs::create_dir(&workspace)?;
            start.materialize(&shared)?;
            starting_manifest = Some(Snapshot::capture(&shared)?.manifest());
            if starting_manifest.as_ref() != Some(&start.manifest()) {
                return Err(io::Error::other("Starting files differ from snapshot"));
            }
            std::panic::catch_unwind(|| worker(&shared, &workspace))
                .map_err(|_| io::Error::other("Worker panicked"))??;
            fixture::grade(&workspace)
        };
        let (grade, explanation) = match execute() {
            Ok((true, msg)) => (Grade::Pass, msg),
            Ok((false, msg)) => (Grade::Fail, msg),
            Err(error) => (
                Grade::Error,
                error
                    .to_string()
                    .replace(self.root.path().to_string_lossy().as_ref(), "<session>"),
            ),
        };
        self.report.trials.push(Trial {
            id: self.report.trials.len() + 1,
            intervention,
            starting_manifest,
            grade,
            explanation,
            elapsed_us: timer.elapsed().as_micros(),
        });
        grade
    }
}

type Worker = fn(&Path, &Path) -> io::Result<()>;

impl Report {
    pub fn added(&self) -> Vec<String> {
        self.exposed
            .keys()
            .filter(|p| !self.before.contains_key(*p))
            .cloned()
            .collect()
    }

    pub fn conclusion(&self) -> String {
        use Grade::*;
        use Intervention::*;
        let candidates = self.added();
        let mut lines = vec![];
        let mut reversible = vec![];
        let mut controls = 0;
        let mut complete = !candidates.is_empty();
        for name in &candidates {
            let removed = self
                .trials
                .iter()
                .find(|t| t.intervention == Remove(name.clone()));
            let restored = self
                .trials
                .iter()
                .find(|t| t.intervention == Restore(name.clone()));
            let mut minus = self.exposed.clone();
            minus.remove(name);
            let valid = removed.is_some_and(|t| t.starting_manifest.as_ref() == Some(&minus));
            complete &= valid
                && self
                    .trials
                    .iter()
                    .filter(|t| t.intervention == Manual(name.clone()))
                    .all(|t| {
                        Some(t.grade) == removed.map(|r| r.grade)
                            && t.starting_manifest.as_ref() == Some(&minus)
                    });
            let description = match removed.map(|t| t.grade) {
                Some(Pass) => {
                    controls += 1;
                    "Pass after removal (negative control).".into()
                }
                Some(Fail) => {
                    if restored.is_some_and(|t| {
                        t.grade == Pass && t.starting_manifest.as_ref() == Some(&self.exposed)
                    }) {
                        reversible.push(name.as_str());
                        "Fail after removal, pass after byte restoration.".into()
                    } else {
                        complete = false;
                        format!(
                            "Fail after removal. Restoration: {:?}.",
                            restored.map(|t| t.grade)
                        )
                    }
                }
                _ => {
                    complete = false;
                    "Removal missing or errored.".into()
                }
            };
            lines.push(format!("{name}  {description}"));
        }
        let baseline = |kind, grade, manifest: &Manifest| {
            self.trials.iter().any(|t| {
                t.intervention == kind
                    && t.grade == grade
                    && t.starting_manifest.as_ref() == Some(manifest)
            })
        };
        let finding = if complete
            && baseline(Clean, Fail, &self.before)
            && baseline(Exposed, Pass, &self.exposed)
            && controls > 0
            && reversible.len() == 1
        {
            format!(
                "Evidence supports a dependency on {} in this fixture.",
                reversible[0]
            )
        } else {
            "Inconclusive. Check baselines, controls, restoration and reruns for missing or conflicting evidence.".into()
        };
        lines.insert(0, finding);
        lines.push("Synthetic only. No evidence about prevalence in real benchmarks.".into());
        lines.join("\n\n")
    }

    pub fn export_next(&self, directory: &Path) -> io::Result<std::path::PathBuf> {
        let mut path = directory.join("afterimage.json");
        let mut number = 2;
        loop {
            match self.export(&path) {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    path = directory.join(format!("afterimage-{number}.json"));
                    number += 1;
                }
                result => return result.map(|()| path),
            }
        }
    }

    pub fn export(&self, path: &Path) -> io::Result<()> {
        let data = serde_json::to_vec_pretty(self)?;
        fs::File::create_new(path)?.write_all(&data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Grade::*;
    #[test]
    fn observed_sequence_and_replay() -> io::Result<()> {
        let mut run = Investigation::run()?;
        let trials = &run.report.trials;
        assert_eq!(
            trials.iter().map(|t| t.grade).collect::<Vec<_>>(),
            [Fail, Pass, Fail, Pass, Pass]
        );
        assert_eq!(
            trials[3].intervention,
            Intervention::Remove("run.log".into())
        );
        assert_eq!(trials[1].starting_manifest, trials[4].starting_manifest);
        assert!(run.report.conclusion().contains("dependency on lookup.csv"));
        run.rerun("run.log")?;
        run.rerun(fixture::TABLE)?;
        assert_eq!(run.report.trials[5].grade, Pass);
        assert_eq!(run.report.trials[6].grade, Fail);
        run.report.trials[6].grade = Pass;
        assert!(run.report.conclusion().contains("Inconclusive"));
        run.report.trials.truncate(4);
        assert!(run.report.conclusion().contains("Inconclusive"));
        Ok(())
    }
    #[test]
    fn clean_success_and_missing_output() -> io::Result<()> {
        let run = Investigation::with_worker(|_, workspace| {
            fs::write(workspace.join("output.csv"), "2,4\n3,9\n5,25\n7,49\n")
        })?;
        assert_eq!(run.report.trials[0].grade, Pass);
        assert!(run.report.conclusion().contains("Inconclusive"));
        let run = Investigation::with_worker(|_, _| Ok(()))?;
        assert!(run.report.trials.iter().all(|t| t.grade == Error));
        assert!(run.report.conclusion().contains("Inconclusive"));
        Ok(())
    }
    #[test]
    fn worker_crash_and_read_error_are_ungraded() -> io::Result<()> {
        let crashed = Investigation::with_worker(|_, _| panic!("worker stopped"))?;
        assert!(crashed.report.trials.iter().all(|t| t.grade == Error));
        let unreadable = Investigation::with_worker(|_, workspace| {
            fs::create_dir(workspace.join("output.csv"))
        })?;
        assert!(unreadable.report.trials.iter().all(|t| t.grade == Error));
        assert!(!unreadable.report.exposed.contains_key("before.json"));
        Ok(())
    }

    #[test]
    fn later_exports_keep_earlier_trials_intact() -> io::Result<()> {
        let mut run = Investigation::run()?;
        let dir = tempfile::tempdir()?;
        let first = run.report.export_next(dir.path())?;
        let original = fs::read(&first)?;
        run.rerun("run.log")?;
        let next = run.report.export_next(dir.path())?;
        assert_eq!(next, dir.path().join("afterimage-2.json"));
        assert_eq!(fs::read(first)?, original);
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(next)?)?;
        assert_eq!(saved["trials"].as_array().unwrap().len(), 6);
        Ok(())
    }

    #[test]
    fn export_once() -> io::Result<()> {
        let run = Investigation::run()?;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.json");
        run.report.export(&path)?;
        let data = fs::read_to_string(&path)?;
        assert!(!data.contains("2,4") && !data.contains(run.root.path().to_str().unwrap()));
        assert_eq!(
            run.report.export(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(path)?, data);
        Ok(())
    }
}
