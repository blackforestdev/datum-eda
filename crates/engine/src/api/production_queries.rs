//! Production status from one immutable native Project generation.
use crate::api::native_write::artifacts::latest_journaled_artifact_id;
use crate::substrate::{
    ArtifactMetadata, ArtifactRun, DesignModel, OutputJob, OutputJobRun, OutputJobRunStatus,
};
use serde::Serialize;
use uuid::Uuid;
#[derive(Debug, Clone, Serialize)]
pub struct NativeProjectOutputJobsView {
    pub contract: &'static str,
    pub project_id: String,
    pub model_revision: String,
    pub output_job_count: usize,
    pub output_jobs: Vec<NativeProjectOutputJobStatusView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeProjectOutputJobStatusView {
    #[serde(flatten)]
    pub output_job: OutputJob,
    pub status: &'static str,
    pub execution_count: usize,
    pub latest_run: Option<OutputJobRun>,
    pub artifacts: Vec<ArtifactMetadata>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NativeProjectArtifactsView {
    pub contract: &'static str,
    pub project_id: String,
    pub model_revision: String,
    pub artifact_count: usize,
    pub artifact_run_count: usize,
    pub output_job_run_count: usize,
    pub latest_artifact_id: Option<Uuid>,
    pub latest_artifact_run_id: Option<Uuid>,
    pub latest_output_job_run_id: Option<Uuid>,
    pub artifacts: Vec<ArtifactMetadata>,
    pub artifact_runs: Vec<ArtifactRun>,
    pub output_job_runs: Vec<OutputJobRun>,
}

pub fn output_jobs(model: &DesignModel) -> NativeProjectOutputJobsView {
    let output_jobs = model
        .output_jobs
        .values()
        .map(|job| {
            let mut runs = model
                .output_job_runs
                .values()
                .filter(|run| run.output_job == job.id)
                .cloned()
                .collect::<Vec<_>>();
            runs.sort_by(compare_output_job_runs);
            let latest_run = runs.last().cloned();
            let artifacts = model
                .artifact_metadata
                .values()
                .filter(|artifact| artifact.output_job == Some(job.id))
                .cloned()
                .collect::<Vec<_>>();
            NativeProjectOutputJobStatusView {
                output_job: job.clone(),
                status: latest_run
                    .as_ref()
                    .map(output_job_run_status_name)
                    .unwrap_or("never_run"),
                execution_count: runs.len(),
                latest_run,
                artifacts,
            }
        })
        .collect::<Vec<_>>();
    NativeProjectOutputJobsView {
        contract: "output_job_list_v1",
        project_id: model.project.project_id.to_string(),
        model_revision: model.model_revision.0.clone(),
        output_job_count: output_jobs.len(),
        output_jobs,
    }
}

pub fn artifacts(model: &DesignModel) -> NativeProjectArtifactsView {
    let artifacts = model
        .artifact_metadata
        .values()
        .cloned()
        .collect::<Vec<_>>();
    let mut artifact_runs = model.artifact_runs.values().cloned().collect::<Vec<_>>();
    artifact_runs.sort_by_key(|run| (run.run_sequence, run.run_id));
    let mut output_job_runs = model
        .output_job_runs
        .values()
        .filter(|run| run.artifact_id.is_some())
        .cloned()
        .collect::<Vec<_>>();
    output_job_runs.sort_by_key(|run| (run.output_job, run.run_sequence, run.run_id));
    let latest_artifact_id = latest_artifact_id(model, &artifacts);
    let latest_artifact_run_id = latest_artifact_run_id(&artifact_runs);
    let latest_output_job_run_id = latest_output_job_run_id(&output_job_runs);
    NativeProjectArtifactsView {
        contract: "artifact_metadata_list_v1",
        project_id: model.project.project_id.to_string(),
        model_revision: model.model_revision.0.clone(),
        artifact_count: artifacts.len(),
        artifact_run_count: artifact_runs.len(),
        output_job_run_count: output_job_runs.len(),
        latest_artifact_id,
        latest_artifact_run_id,
        latest_output_job_run_id,
        artifacts,
        artifact_runs,
        output_job_runs,
    }
}

fn output_job_run_status_name(run: &OutputJobRun) -> &'static str {
    match run.status {
        OutputJobRunStatus::Running => "running",
        OutputJobRunStatus::Succeeded => "succeeded",
        OutputJobRunStatus::Failed => "failed",
        OutputJobRunStatus::Canceled => "canceled",
    }
}

fn compare_output_job_runs(a: &OutputJobRun, b: &OutputJobRun) -> std::cmp::Ordering {
    a.run_sequence
        .cmp(&b.run_sequence)
        .then_with(|| a.run_id.cmp(&b.run_id))
}

fn latest_artifact_run_id(runs: &[ArtifactRun]) -> Option<Uuid> {
    runs.iter()
        .max_by(|a, b| {
            a.run_sequence
                .cmp(&b.run_sequence)
                .then_with(|| a.run_id.cmp(&b.run_id))
        })
        .map(|run| run.run_id)
}

fn latest_output_job_run_id(runs: &[OutputJobRun]) -> Option<Uuid> {
    runs.iter()
        .max_by(|a, b| {
            a.run_sequence
                .cmp(&b.run_sequence)
                .then_with(|| a.run_id.cmp(&b.run_id))
        })
        .map(|run| run.run_id)
}

fn latest_artifact_id(model: &DesignModel, artifacts: &[ArtifactMetadata]) -> Option<Uuid> {
    let existing = artifacts
        .iter()
        .map(|artifact| artifact.artifact_id)
        .collect::<std::collections::BTreeSet<_>>();
    if let Some(latest_journaled) = latest_journaled_artifact_id(model, &existing) {
        return Some(latest_journaled);
    }

    artifacts
        .iter()
        .max_by(|a, b| {
            a.model_revision
                .0
                .cmp(&b.model_revision.0)
                .then_with(|| a.artifact_id.cmp(&b.artifact_id))
        })
        .map(|artifact| artifact.artifact_id)
}
