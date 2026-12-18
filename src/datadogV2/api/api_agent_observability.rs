// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use async_stream::try_stream;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use futures_core::stream::Stream;
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// ExportLLMObsDatasetOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::export_llm_obs_dataset`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ExportLLMObsDatasetOptionalParams {
    /// Export format for the dataset contents. Only `csv` is currently supported.
    pub format: Option<crate::datadogV2::model::LLMObsDatasetExportFormat>,
    /// Version of the dataset to export. If omitted, the current version is used. Must be between 0 and the current version of the dataset, inclusive.
    pub version: Option<i64>,
}

impl ExportLLMObsDatasetOptionalParams {
    /// Export format for the dataset contents. Only `csv` is currently supported.
    pub fn format(mut self, value: crate::datadogV2::model::LLMObsDatasetExportFormat) -> Self {
        self.format = Some(value);
        self
    }
    /// Version of the dataset to export. If omitted, the current version is used. Must be between 0 and the current version of the dataset, inclusive.
    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }
}

/// GetLLMObsAnnotatedInteractionOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::get_llm_obs_annotated_interaction`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetLLMObsAnnotatedInteractionOptionalParams {
    /// Maximum number of events to return. Defaults to 10.
    pub limit: Option<i32>,
    /// Cursor from the previous response to retrieve the next page of events.
    pub cursor: Option<String>,
}

impl GetLLMObsAnnotatedInteractionOptionalParams {
    /// Maximum number of events to return. Defaults to 10.
    pub fn limit(mut self, value: i32) -> Self {
        self.limit = Some(value);
        self
    }
    /// Cursor from the previous response to retrieve the next page of events.
    pub fn cursor(mut self, value: String) -> Self {
        self.cursor = Some(value);
        self
    }
}

/// GetLLMObsAnnotatedInteractionsByTraceIDsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::get_llm_obs_annotated_interactions_by_trace_i_ds`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetLLMObsAnnotatedInteractionsByTraceIDsOptionalParams {
    /// Pagination offset. Must be >= 0. Defaults to 0.
    pub offset: Option<i32>,
    /// Maximum number of results to return. Must be > 0. Defaults to 100.
    pub limit: Option<i32>,
}

impl GetLLMObsAnnotatedInteractionsByTraceIDsOptionalParams {
    /// Pagination offset. Must be >= 0. Defaults to 0.
    pub fn offset(mut self, value: i32) -> Self {
        self.offset = Some(value);
        self
    }
    /// Maximum number of results to return. Must be > 0. Defaults to 100.
    pub fn limit(mut self, value: i32) -> Self {
        self.limit = Some(value);
        self
    }
}

/// GetLLMObsPromptOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::get_llm_obs_prompt`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetLLMObsPromptOptionalParams {
    /// **Deprecated.** Optional label of the prompt version to return. Do not use this parameter for new integrations. If omitted, the latest version is returned. If the prompt has no labels, the latest version is returned even when a label is requested. If the prompt has labels but none match the requested label, a 404 response is returned.
    pub label: Option<String>,
}

impl GetLLMObsPromptOptionalParams {
    /// **Deprecated.** Optional label of the prompt version to return. Do not use this parameter for new integrations. If omitted, the latest version is returned. If the prompt has no labels, the latest version is returned even when a label is requested. If the prompt has labels but none match the requested label, a 404 response is returned.
    pub fn label(mut self, value: String) -> Self {
        self.label = Some(value);
        self
    }
}

/// ListLLMObsAnnotationQueuesOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_annotation_queues`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsAnnotationQueuesOptionalParams {
    /// Filter annotation queues by project ID. Cannot be used together with `queueIds`.
    pub project_id: Option<String>,
    /// Filter annotation queues by queue IDs (comma-separated). Cannot be used together with `projectId`.
    pub queue_ids: Option<Vec<String>>,
}

impl ListLLMObsAnnotationQueuesOptionalParams {
    /// Filter annotation queues by project ID. Cannot be used together with `queueIds`.
    pub fn project_id(mut self, value: String) -> Self {
        self.project_id = Some(value);
        self
    }
    /// Filter annotation queues by queue IDs (comma-separated). Cannot be used together with `projectId`.
    pub fn queue_ids(mut self, value: Vec<String>) -> Self {
        self.queue_ids = Some(value);
        self
    }
}

/// ListLLMObsCustomPricingCatalogOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_custom_pricing_catalog`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsCustomPricingCatalogOptionalParams {
    /// Provider to search, such as `openai`.
    pub provider_id: Option<String>,
    /// Model to search for. Uses fuzzy matching against catalog model IDs.
    pub model_id: Option<String>,
    /// Cursor from `meta.after` of the previous page. A malformed cursor returns `400`.
    pub page_cursor: Option<String>,
    /// Maximum number of models to return. Values above 100 are capped at 100.
    /// If not set, a search returns 25 models, and a request with neither `provider_id`
    /// nor `model_id` returns the whole catalog in one page.
    pub page_limit: Option<i64>,
}

impl ListLLMObsCustomPricingCatalogOptionalParams {
    /// Provider to search, such as `openai`.
    pub fn provider_id(mut self, value: String) -> Self {
        self.provider_id = Some(value);
        self
    }
    /// Model to search for. Uses fuzzy matching against catalog model IDs.
    pub fn model_id(mut self, value: String) -> Self {
        self.model_id = Some(value);
        self
    }
    /// Cursor from `meta.after` of the previous page. A malformed cursor returns `400`.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Maximum number of models to return. Values above 100 are capped at 100.
    /// If not set, a search returns 25 models, and a request with neither `provider_id`
    /// nor `model_id` returns the whole catalog in one page.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListLLMObsDatasetRecordsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_dataset_records`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsDatasetRecordsOptionalParams {
    /// Retrieve records from a specific dataset version. Defaults to the current version.
    pub filter_version: Option<i64>,
    /// Use the Pagination cursor to retrieve the next page of results.
    pub page_cursor: Option<String>,
    /// Maximum number of results to return per page.
    pub page_limit: Option<i64>,
}

impl ListLLMObsDatasetRecordsOptionalParams {
    /// Retrieve records from a specific dataset version. Defaults to the current version.
    pub fn filter_version(mut self, value: i64) -> Self {
        self.filter_version = Some(value);
        self
    }
    /// Use the Pagination cursor to retrieve the next page of results.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Maximum number of results to return per page.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListLLMObsDatasetsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_datasets`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsDatasetsOptionalParams {
    /// Filter datasets by name.
    pub filter_name: Option<String>,
    /// Filter datasets by dataset ID.
    pub filter_id: Option<String>,
    /// Use the Pagination cursor to retrieve the next page of results.
    pub page_cursor: Option<String>,
    /// Maximum number of results to return per page.
    pub page_limit: Option<i64>,
}

impl ListLLMObsDatasetsOptionalParams {
    /// Filter datasets by name.
    pub fn filter_name(mut self, value: String) -> Self {
        self.filter_name = Some(value);
        self
    }
    /// Filter datasets by dataset ID.
    pub fn filter_id(mut self, value: String) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Use the Pagination cursor to retrieve the next page of results.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Maximum number of results to return per page.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListLLMObsExperimentEventsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_experiment_events`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsExperimentEventsOptionalParams {
    /// Maximum number of spans to return per page. Defaults to 5000.
    pub page_limit: Option<i64>,
    /// Opaque cursor from a previous response to fetch the next page of results.
    pub page_cursor: Option<String>,
}

impl ListLLMObsExperimentEventsOptionalParams {
    /// Maximum number of spans to return per page. Defaults to 5000.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Opaque cursor from a previous response to fetch the next page of results.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
}

/// ListLLMObsExperimentsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_experiments`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsExperimentsOptionalParams {
    /// Filter experiments by project ID. Required if `filter[dataset_id]` is not provided.
    pub filter_project_id: Option<String>,
    /// Filter experiments by dataset ID.
    pub filter_dataset_id: Option<String>,
    /// Filter experiments by experiment ID. Can be specified multiple times.
    pub filter_id: Option<String>,
    /// Filter experiments by their exact run name.
    pub filter_name: Option<String>,
    /// Filter by logical experiment name. This is the `name` field set when creating an experiment through `POST /experiments`. Returns all experiment runs that share the same name, enabling cross-commit and cross-branch comparisons.
    pub filter_experiment: Option<String>,
    /// Filter by JSONB metadata containment. Provide a JSON object string where
    /// experiments whose metadata contains all specified key-value pairs are returned.
    /// For example: `{"commit":"abc123","branch":"main"}`.
    pub filter_metadata: Option<String>,
    /// Filter experiments by the ID of their parent (baseline) experiment. Returns all experiments that were run against the given baseline. Can be specified multiple times.
    pub filter_parent_experiment_id: Option<String>,
    /// When `true`, return only soft-deleted experiments. Defaults to `false`.
    pub filter_is_deleted: Option<bool>,
    /// When `true`, enrich each experiment with its author's user data in the `author` field.
    pub include_user_data: Option<bool>,
    /// When `true`, enrich each experiment with its dataset name in the `dataset_name` field.
    pub include_dataset_names: Option<bool>,
    /// Use the pagination cursor returned in `meta.after` to retrieve the next page of results.
    pub page_cursor: Option<String>,
    /// Maximum number of results to return per page. Values above 5000 are clamped
    /// to 5000. Defaults to 5000.
    pub page_limit: Option<i64>,
}

impl ListLLMObsExperimentsOptionalParams {
    /// Filter experiments by project ID. Required if `filter[dataset_id]` is not provided.
    pub fn filter_project_id(mut self, value: String) -> Self {
        self.filter_project_id = Some(value);
        self
    }
    /// Filter experiments by dataset ID.
    pub fn filter_dataset_id(mut self, value: String) -> Self {
        self.filter_dataset_id = Some(value);
        self
    }
    /// Filter experiments by experiment ID. Can be specified multiple times.
    pub fn filter_id(mut self, value: String) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Filter experiments by their exact run name.
    pub fn filter_name(mut self, value: String) -> Self {
        self.filter_name = Some(value);
        self
    }
    /// Filter by logical experiment name. This is the `name` field set when creating an experiment through `POST /experiments`. Returns all experiment runs that share the same name, enabling cross-commit and cross-branch comparisons.
    pub fn filter_experiment(mut self, value: String) -> Self {
        self.filter_experiment = Some(value);
        self
    }
    /// Filter by JSONB metadata containment. Provide a JSON object string where
    /// experiments whose metadata contains all specified key-value pairs are returned.
    /// For example: `{"commit":"abc123","branch":"main"}`.
    pub fn filter_metadata(mut self, value: String) -> Self {
        self.filter_metadata = Some(value);
        self
    }
    /// Filter experiments by the ID of their parent (baseline) experiment. Returns all experiments that were run against the given baseline. Can be specified multiple times.
    pub fn filter_parent_experiment_id(mut self, value: String) -> Self {
        self.filter_parent_experiment_id = Some(value);
        self
    }
    /// When `true`, return only soft-deleted experiments. Defaults to `false`.
    pub fn filter_is_deleted(mut self, value: bool) -> Self {
        self.filter_is_deleted = Some(value);
        self
    }
    /// When `true`, enrich each experiment with its author's user data in the `author` field.
    pub fn include_user_data(mut self, value: bool) -> Self {
        self.include_user_data = Some(value);
        self
    }
    /// When `true`, enrich each experiment with its dataset name in the `dataset_name` field.
    pub fn include_dataset_names(mut self, value: bool) -> Self {
        self.include_dataset_names = Some(value);
        self
    }
    /// Use the pagination cursor returned in `meta.after` to retrieve the next page of results.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Maximum number of results to return per page. Values above 5000 are clamped
    /// to 5000. Defaults to 5000.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListLLMObsPatternsClusteredPointsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_patterns_clustered_points`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsPatternsClusteredPointsOptionalParams {
    /// Maximum number of clustered points to return per page.
    pub page_size: Option<i64>,
    /// Pagination token to retrieve the next page of clustered points.
    pub page_token: Option<String>,
}

impl ListLLMObsPatternsClusteredPointsOptionalParams {
    /// Maximum number of clustered points to return per page.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Pagination token to retrieve the next page of clustered points.
    pub fn page_token(mut self, value: String) -> Self {
        self.page_token = Some(value);
        self
    }
}

/// ListLLMObsPatternsTopicsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_patterns_topics`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsPatternsTopicsOptionalParams {
    /// The ID of a specific patterns run. Defaults to the most recent completed run.
    pub run_id: Option<String>,
}

impl ListLLMObsPatternsTopicsOptionalParams {
    /// The ID of a specific patterns run. Defaults to the most recent completed run.
    pub fn run_id(mut self, value: String) -> Self {
        self.run_id = Some(value);
        self
    }
}

/// ListLLMObsPatternsTopicsWithClusteredPointsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_patterns_topics_with_clustered_points`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsPatternsTopicsWithClusteredPointsOptionalParams {
    /// The ID of a specific patterns run. Defaults to the most recent completed run.
    pub run_id: Option<String>,
    /// When true, enrich each clustered point with span metrics such as status,
    /// duration, token counts, estimated cost, and evaluations.
    pub include_metrics: Option<bool>,
}

impl ListLLMObsPatternsTopicsWithClusteredPointsOptionalParams {
    /// The ID of a specific patterns run. Defaults to the most recent completed run.
    pub fn run_id(mut self, value: String) -> Self {
        self.run_id = Some(value);
        self
    }
    /// When true, enrich each clustered point with span metrics such as status,
    /// duration, token counts, estimated cost, and evaluations.
    pub fn include_metrics(mut self, value: bool) -> Self {
        self.include_metrics = Some(value);
        self
    }
}

/// ListLLMObsProjectsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_projects`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsProjectsOptionalParams {
    /// Filter projects by project ID.
    pub filter_id: Option<String>,
    /// Filter projects by name.
    pub filter_name: Option<String>,
    /// Use the Pagination cursor to retrieve the next page of results.
    pub page_cursor: Option<String>,
    /// Maximum number of results to return per page.
    pub page_limit: Option<i64>,
}

impl ListLLMObsProjectsOptionalParams {
    /// Filter projects by project ID.
    pub fn filter_id(mut self, value: String) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Filter projects by name.
    pub fn filter_name(mut self, value: String) -> Self {
        self.filter_name = Some(value);
        self
    }
    /// Use the Pagination cursor to retrieve the next page of results.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Maximum number of results to return per page.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListLLMObsPromptsOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_prompts`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsPromptsOptionalParams {
    /// Optional filter for prompts by prompt ID.
    pub filter_prompt_id: Option<String>,
}

impl ListLLMObsPromptsOptionalParams {
    /// Optional filter for prompts by prompt ID.
    pub fn filter_prompt_id(mut self, value: String) -> Self {
        self.filter_prompt_id = Some(value);
        self
    }
}

/// ListLLMObsSpansOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::list_llm_obs_spans`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListLLMObsSpansOptionalParams {
    /// Start of the time range. Accepts ISO 8601 or relative format (e.g., `now-15m`). Defaults to `now-15m`.
    pub filter_from: Option<String>,
    /// End of the time range. Accepts ISO 8601 or relative format. Defaults to `now`.
    pub filter_to: Option<String>,
    /// Search query using Agent Observability query syntax. Supports attribute filters using the field:value syntax (e.g. session_id, trace_id, ml_app, meta.span.kind). When provided, structured field filters (`filter[span_id]`, `filter[trace_id]`, etc.) are ignored.
    pub filter_query: Option<String>,
    /// Filter by exact span ID.
    pub filter_span_id: Option<String>,
    /// Filter by exact trace ID.
    pub filter_trace_id: Option<String>,
    /// Filter by span kind (e.g., llm, agent, tool, task, workflow).
    pub filter_span_kind: Option<String>,
    /// Filter by span name.
    pub filter_span_name: Option<String>,
    /// Filter by ML application name.
    pub filter_ml_app: Option<String>,
    /// Maximum number of spans to return. Defaults to `10`.
    pub page_limit: Option<i64>,
    /// Cursor from the previous response to retrieve the next page.
    pub page_cursor: Option<String>,
    /// Sort order for the results.
    pub sort: Option<String>,
    /// Whether to include attachment data in the response. Defaults to `true`.
    pub include_attachments: Option<bool>,
}

impl ListLLMObsSpansOptionalParams {
    /// Start of the time range. Accepts ISO 8601 or relative format (e.g., `now-15m`). Defaults to `now-15m`.
    pub fn filter_from(mut self, value: String) -> Self {
        self.filter_from = Some(value);
        self
    }
    /// End of the time range. Accepts ISO 8601 or relative format. Defaults to `now`.
    pub fn filter_to(mut self, value: String) -> Self {
        self.filter_to = Some(value);
        self
    }
    /// Search query using Agent Observability query syntax. Supports attribute filters using the field:value syntax (e.g. session_id, trace_id, ml_app, meta.span.kind). When provided, structured field filters (`filter[span_id]`, `filter[trace_id]`, etc.) are ignored.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Filter by exact span ID.
    pub fn filter_span_id(mut self, value: String) -> Self {
        self.filter_span_id = Some(value);
        self
    }
    /// Filter by exact trace ID.
    pub fn filter_trace_id(mut self, value: String) -> Self {
        self.filter_trace_id = Some(value);
        self
    }
    /// Filter by span kind (e.g., llm, agent, tool, task, workflow).
    pub fn filter_span_kind(mut self, value: String) -> Self {
        self.filter_span_kind = Some(value);
        self
    }
    /// Filter by span name.
    pub fn filter_span_name(mut self, value: String) -> Self {
        self.filter_span_name = Some(value);
        self
    }
    /// Filter by ML application name.
    pub fn filter_ml_app(mut self, value: String) -> Self {
        self.filter_ml_app = Some(value);
        self
    }
    /// Maximum number of spans to return. Defaults to `10`.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Cursor from the previous response to retrieve the next page.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Sort order for the results.
    pub fn sort(mut self, value: String) -> Self {
        self.sort = Some(value);
        self
    }
    /// Whether to include attachment data in the response. Defaults to `true`.
    pub fn include_attachments(mut self, value: bool) -> Self {
        self.include_attachments = Some(value);
        self
    }
}

/// UploadLLMObsDatasetRecordsFileOptionalParams is a struct for passing parameters to the method [`AgentObservabilityAPI::upload_llm_obs_dataset_records_file`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct UploadLLMObsDatasetRecordsFileOptionalParams {
    /// The records file to upload. Currently only CSV is supported. The file must include an `input` column. Optional columns include `id`, `expected_output`, `metadata`, and `tags`.
    pub file: Option<Vec<u8>>,
    /// Whether to skip records whose `input` already exists in the dataset. Defaults to `false`.
    pub deduplicate: Option<bool>,
    /// Whether to overwrite existing records that share the same user-provided `id`. Defaults to `true`.
    pub overwrite: Option<bool>,
    /// Tags to apply to every uploaded record, in addition to any tags defined on individual rows. Can be repeated, e.g. `tags=env:prod&tags=team:ai`.
    pub tags: Option<Vec<String>>,
    /// Whether to enrich the response with user metadata.
    pub include_user_data: Option<bool>,
}

impl UploadLLMObsDatasetRecordsFileOptionalParams {
    /// The records file to upload. Currently only CSV is supported. The file must include an `input` column. Optional columns include `id`, `expected_output`, `metadata`, and `tags`.
    pub fn file(mut self, value: Vec<u8>) -> Self {
        self.file = Some(value);
        self
    }
    /// Whether to skip records whose `input` already exists in the dataset. Defaults to `false`.
    pub fn deduplicate(mut self, value: bool) -> Self {
        self.deduplicate = Some(value);
        self
    }
    /// Whether to overwrite existing records that share the same user-provided `id`. Defaults to `true`.
    pub fn overwrite(mut self, value: bool) -> Self {
        self.overwrite = Some(value);
        self
    }
    /// Tags to apply to every uploaded record, in addition to any tags defined on individual rows. Can be repeated, e.g. `tags=env:prod&tags=team:ai`.
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }
    /// Whether to enrich the response with user metadata.
    pub fn include_user_data(mut self, value: bool) -> Self {
        self.include_user_data = Some(value);
        self
    }
}

/// AggregateLLMObsExperimentationError is a struct for typed errors of method [`AgentObservabilityAPI::aggregate_llm_obs_experimentation`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AggregateLLMObsExperimentationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// BatchUpdateLLMObsDatasetError is a struct for typed errors of method [`AgentObservabilityAPI::batch_update_llm_obs_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BatchUpdateLLMObsDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CloneLLMObsDatasetError is a struct for typed errors of method [`AgentObservabilityAPI::clone_llm_obs_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CloneLLMObsDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsAnnotationQueueError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_annotation_queue`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsAnnotationQueueError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsAnnotationQueueInteractionsError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_annotation_queue_interactions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsAnnotationQueueInteractionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsCustomPricingRuleError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_custom_pricing_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsCustomPricingRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsDatasetError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsDatasetRecordsError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_dataset_records`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsDatasetRecordsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsExperimentError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_experiment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsExperimentError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsExperimentEventsError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_experiment_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsExperimentEventsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsIntegrationInferenceError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_integration_inference`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsIntegrationInferenceError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsProjectError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_project`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsProjectError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsPromptError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_prompt`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsPromptError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateLLMObsPromptVersionError is a struct for typed errors of method [`AgentObservabilityAPI::create_llm_obs_prompt_version`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateLLMObsPromptVersionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsAnnotationQueueError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_annotation_queue`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsAnnotationQueueError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsAnnotationQueueInteractionsError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_annotation_queue_interactions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsAnnotationQueueInteractionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsAnnotationsError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_annotations`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsAnnotationsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsCustomEvalConfigError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_custom_eval_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsCustomEvalConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsCustomPricingRuleError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_custom_pricing_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsCustomPricingRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsDatasetRecordsError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_dataset_records`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsDatasetRecordsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsDatasetsError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_datasets`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsDatasetsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsExperimentsError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_experiments`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsExperimentsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsPatternsConfigError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_patterns_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsPatternsConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsProjectsError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_projects`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsProjectsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteLLMObsPromptError is a struct for typed errors of method [`AgentObservabilityAPI::delete_llm_obs_prompt`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteLLMObsPromptError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ExportLLMObsDatasetError is a struct for typed errors of method [`AgentObservabilityAPI::export_llm_obs_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExportLLMObsDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsAnnotatedInteractionError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_annotated_interaction`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsAnnotatedInteractionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsAnnotatedInteractionsError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_annotated_interactions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsAnnotatedInteractionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsAnnotatedInteractionsByTraceIDsError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_annotated_interactions_by_trace_i_ds`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsAnnotatedInteractionsByTraceIDsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsAnnotationQueueLabelSchemaError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_annotation_queue_label_schema`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsAnnotationQueueLabelSchemaError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsCustomEvalConfigError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_custom_eval_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsCustomEvalConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsDatasetDraftStateError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_dataset_draft_state`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsDatasetDraftStateError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsPatternsConfigError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_patterns_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsPatternsConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsPatternsRunStatusError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_patterns_run_status`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsPatternsRunStatusError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsPromptError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_prompt`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsPromptError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetLLMObsPromptVersionError is a struct for typed errors of method [`AgentObservabilityAPI::get_llm_obs_prompt_version`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetLLMObsPromptVersionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsAnnotationQueuesError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_annotation_queues`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsAnnotationQueuesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsCustomEvalConfigsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_custom_eval_configs`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsCustomEvalConfigsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsCustomPricingCatalogError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_custom_pricing_catalog`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsCustomPricingCatalogError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsCustomPricingRulesError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_custom_pricing_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsCustomPricingRulesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsDatasetRecordsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_dataset_records`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsDatasetRecordsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsDatasetVersionsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_dataset_versions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsDatasetVersionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsDatasetsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_datasets`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsDatasetsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsExperimentEventsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_experiment_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsExperimentEventsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsExperimentEventsV1Error is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_experiment_events_v1`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsExperimentEventsV1Error {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsExperimentEventsV2Error is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_experiment_events_v2`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsExperimentEventsV2Error {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsExperimentsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_experiments`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsExperimentsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsIntegrationAccountsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_integration_accounts`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsIntegrationAccountsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsIntegrationModelsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_integration_models`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsIntegrationModelsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPatternsClusteredPointsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_patterns_clustered_points`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPatternsClusteredPointsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPatternsConfigsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_patterns_configs`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPatternsConfigsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPatternsRunsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_patterns_runs`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPatternsRunsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPatternsTemplatesError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_patterns_templates`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPatternsTemplatesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPatternsTopicsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_patterns_topics`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPatternsTopicsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPatternsTopicsWithClusteredPointsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_patterns_topics_with_clustered_points`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPatternsTopicsWithClusteredPointsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsProjectsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_projects`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsProjectsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPromptVersionsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_prompt_versions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPromptVersionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsPromptsError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_prompts`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsPromptsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListLLMObsSpansError is a struct for typed errors of method [`AgentObservabilityAPI::list_llm_obs_spans`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListLLMObsSpansError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// LockLLMObsDatasetDraftStateError is a struct for typed errors of method [`AgentObservabilityAPI::lock_llm_obs_dataset_draft_state`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LockLLMObsDatasetDraftStateError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// RestoreLLMObsDatasetVersionError is a struct for typed errors of method [`AgentObservabilityAPI::restore_llm_obs_dataset_version`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RestoreLLMObsDatasetVersionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SearchLLMObsExperimentationError is a struct for typed errors of method [`AgentObservabilityAPI::search_llm_obs_experimentation`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchLLMObsExperimentationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SearchLLMObsSpansError is a struct for typed errors of method [`AgentObservabilityAPI::search_llm_obs_spans`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchLLMObsSpansError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SimpleSearchLLMObsExperimentationError is a struct for typed errors of method [`AgentObservabilityAPI::simple_search_llm_obs_experimentation`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SimpleSearchLLMObsExperimentationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// TriggerLLMObsPatternsError is a struct for typed errors of method [`AgentObservabilityAPI::trigger_llm_obs_patterns`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TriggerLLMObsPatternsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UnlockLLMObsDatasetDraftStateError is a struct for typed errors of method [`AgentObservabilityAPI::unlock_llm_obs_dataset_draft_state`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UnlockLLMObsDatasetDraftStateError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsAnnotationQueueError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_annotation_queue`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsAnnotationQueueError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsAnnotationQueueLabelSchemaError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_annotation_queue_label_schema`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsAnnotationQueueLabelSchemaError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsCustomEvalConfigError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_custom_eval_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsCustomEvalConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsCustomPricingRuleError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_custom_pricing_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsCustomPricingRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsDatasetError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_dataset`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsDatasetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsDatasetRecordsError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_dataset_records`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsDatasetRecordsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsExperimentError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_experiment`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsExperimentError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsProjectError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_project`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsProjectError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsPromptError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_prompt`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsPromptError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateLLMObsPromptVersionError is a struct for typed errors of method [`AgentObservabilityAPI::update_llm_obs_prompt_version`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateLLMObsPromptVersionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UploadLLMObsDatasetRecordsFileError is a struct for typed errors of method [`AgentObservabilityAPI::upload_llm_obs_dataset_records_file`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UploadLLMObsDatasetRecordsFileError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpsertLLMObsAnnotationsError is a struct for typed errors of method [`AgentObservabilityAPI::upsert_llm_obs_annotations`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpsertLLMObsAnnotationsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpsertLLMObsPatternsConfigError is a struct for typed errors of method [`AgentObservabilityAPI::upsert_llm_obs_patterns_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpsertLLMObsPatternsConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Manage Agent Observability spans, data, projects, datasets, dataset records, experiments, prompts, and annotations.
#[derive(Debug, Clone)]
pub struct AgentObservabilityAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for AgentObservabilityAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl AgentObservabilityAPI {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config(config: datadog::Configuration) -> Self {
        let reqwest_client_builder = {
            let builder = config.apply_headers(reqwest::Client::builder());
            #[cfg(not(target_arch = "wasm32"))]
            let builder = if let Some(proxy_url) = &config.proxy_url {
                builder.proxy(reqwest::Proxy::all(proxy_url).expect("Failed to parse proxy URL"))
            } else {
                builder
            };
            builder
        };

        let middleware_client_builder = {
            let builder =
                reqwest_middleware::ClientBuilder::new(reqwest_client_builder.build().unwrap());
            #[cfg(feature = "retry")]
            let builder = if config.enable_retry {
                struct RetryableStatus;
                impl reqwest_retry::RetryableStrategy for RetryableStatus {
                    fn handle(
                        &self,
                        res: &Result<reqwest::Response, reqwest_middleware::Error>,
                    ) -> Option<reqwest_retry::Retryable> {
                        match res {
                            Ok(success) => reqwest_retry::default_on_request_success(success),
                            Err(_) => None,
                        }
                    }
                }
                let backoff_policy = reqwest_retry::policies::ExponentialBackoff::builder()
                    .build_with_max_retries(config.max_retries);

                let retry_middleware =
                    reqwest_retry::RetryTransientMiddleware::new_with_policy_and_strategy(
                        backoff_policy,
                        RetryableStatus,
                    );

                builder.with(retry_middleware)
            } else {
                builder
            };
            builder
        };

        let client = middleware_client_builder.build();

        Self { config, client }
    }

    pub fn with_client_and_config(
        config: datadog::Configuration,
        client: reqwest_middleware::ClientWithMiddleware,
    ) -> Self {
        Self { config, client }
    }

    /// Execute an analytics aggregation over Agent Observability experimentation data.
    /// Use this endpoint to compute metrics (for example average eval scores) grouped by fields such as `span_id` or `experiment_id`.
    ///
    /// At least one `compute` definition and one `index` must be provided.
    pub async fn aggregate_llm_obs_experimentation(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentationAnalyticsRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentationAnalyticsResponse,
        datadog::Error<AggregateLLMObsExperimentationError>,
    > {
        match self
            .aggregate_llm_obs_experimentation_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Execute an analytics aggregation over Agent Observability experimentation data.
    /// Use this endpoint to compute metrics (for example average eval scores) grouped by fields such as `span_id` or `experiment_id`.
    ///
    /// At least one `compute` definition and one `index` must be provided.
    pub async fn aggregate_llm_obs_experimentation_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentationAnalyticsRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentationAnalyticsResponse>,
        datadog::Error<AggregateLLMObsExperimentationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.aggregate_llm_obs_experimentation";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experimentation/analytics",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsExperimentationAnalyticsResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<AggregateLLMObsExperimentationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Insert, update, and delete records in a single dataset operation. By default, a new dataset version is created when the batch is applied.
    pub async fn batch_update_llm_obs_dataset(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetBatchUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse,
        datadog::Error<BatchUpdateLLMObsDatasetError>,
    > {
        match self
            .batch_update_llm_obs_dataset_with_http_info(project_id, dataset_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Insert, update, and delete records in a single dataset operation. By default, a new dataset version is created when the batch is applied.
    pub async fn batch_update_llm_obs_dataset_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetBatchUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse>,
        datadog::Error<BatchUpdateLLMObsDatasetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.batch_update_llm_obs_dataset";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/batch_update",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<BatchUpdateLLMObsDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Clone a dataset, copying its current records into a new dataset within the same project.
    pub async fn clone_llm_obs_dataset(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetCloneRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetResponse,
        datadog::Error<CloneLLMObsDatasetError>,
    > {
        match self
            .clone_llm_obs_dataset_with_http_info(project_id, dataset_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Clone a dataset, copying its current records into a new dataset within the same project.
    pub async fn clone_llm_obs_dataset_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetCloneRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetResponse>,
        datadog::Error<CloneLLMObsDatasetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.clone_llm_obs_dataset";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/clone",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CloneLLMObsDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create an annotation queue. The `name` and `project_id` fields are required.
    /// An optional `annotation_schema` can be provided to define the labels for the queue.
    /// Optional access-control fields can restrict annotation access to reviewers or assignees.
    /// Fields such as `created_by`, `owned_by`, `created_at`, `modified_by`,
    /// and `modified_at` are inferred by the backend.
    pub async fn create_llm_obs_annotation_queue(
        &self,
        body: crate::datadogV2::model::LLMObsAnnotationQueueRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotationQueueResponse,
        datadog::Error<CreateLLMObsAnnotationQueueError>,
    > {
        match self
            .create_llm_obs_annotation_queue_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create an annotation queue. The `name` and `project_id` fields are required.
    /// An optional `annotation_schema` can be provided to define the labels for the queue.
    /// Optional access-control fields can restrict annotation access to reviewers or assignees.
    /// Fields such as `created_by`, `owned_by`, `created_at`, `modified_by`,
    /// and `modified_at` are inferred by the backend.
    pub async fn create_llm_obs_annotation_queue_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsAnnotationQueueRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotationQueueResponse>,
        datadog::Error<CreateLLMObsAnnotationQueueError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_annotation_queue";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsAnnotationQueueResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsAnnotationQueueError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Add one or more interactions to an annotation queue. At least one
    /// interaction must be provided. Each interaction has a `type`:
    ///
    /// - `trace`, `experiment_trace`, `session`: `content_id` references the
    ///   upstream entity; the server fetches the actual content.
    /// - `display_block`: omit `content_id` and provide the rendered content
    ///   in `display_block`. The server generates `content_id` as a
    ///   deterministic hash of the block list.
    ///
    /// Items of different types can be mixed in a single request.
    pub async fn create_llm_obs_annotation_queue_interactions(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationQueueInteractionsRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotationQueueInteractionsResponse,
        datadog::Error<CreateLLMObsAnnotationQueueInteractionsError>,
    > {
        match self
            .create_llm_obs_annotation_queue_interactions_with_http_info(queue_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Add one or more interactions to an annotation queue. At least one
    /// interaction must be provided. Each interaction has a `type`:
    ///
    /// - `trace`, `experiment_trace`, `session`: `content_id` references the
    ///   upstream entity; the server fetches the actual content.
    /// - `display_block`: omit `content_id` and provide the rendered content
    ///   in `display_block`. The server generates `content_id` as a
    ///   deterministic hash of the block list.
    ///
    /// Items of different types can be mixed in a single request.
    pub async fn create_llm_obs_annotation_queue_interactions_with_http_info(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationQueueInteractionsRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::LLMObsAnnotationQueueInteractionsResponse,
        >,
        datadog::Error<CreateLLMObsAnnotationQueueInteractionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_annotation_queue_interactions";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/interactions",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsAnnotationQueueInteractionsResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsAnnotationQueueInteractionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a custom pricing rule. The required fields depend on `rule_type`:
    ///
    /// - `multiplier_for_model`: `provider_id`, `model_id`, and `multiplier`.
    /// - `multiplier_for_provider`: `provider_id` and `multiplier`. `model_id` must not be set.
    /// - `custom_catalog_rates`: `provider_id`, `model_id`, and at least one rate or tier.
    /// - `custom_model`: `provider_id`, `model_id`, `non_cached_input_mtok`, and `output_mtok`.
    ///
    /// Provider and model IDs are stored lowercase and match catalog IDs regardless of case.
    /// Catalog rules must name a provider or model in the public pricing catalog. An organization
    /// can have one rule per provider, model, and service tier, one `multiplier_for_provider` rule
    /// per provider, and at most 500 rules. Request bodies are limited to 64 KiB.
    ///
    /// The response can include `warnings`. For example, a `custom_model` rule whose model the
    /// catalog already prices under another ID replaces that price, and a `custom_catalog_rates`
    /// rule that sets base input or output rates without `extra_tiers` on a model with public
    /// long-context tiers also applies those rates to long-context spans.
    pub async fn create_llm_obs_custom_pricing_rule(
        &self,
        body: crate::datadogV2::model::LLMObsCustomPricingRuleCreateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsCustomPricingRuleResponse,
        datadog::Error<CreateLLMObsCustomPricingRuleError>,
    > {
        match self
            .create_llm_obs_custom_pricing_rule_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a custom pricing rule. The required fields depend on `rule_type`:
    ///
    /// - `multiplier_for_model`: `provider_id`, `model_id`, and `multiplier`.
    /// - `multiplier_for_provider`: `provider_id` and `multiplier`. `model_id` must not be set.
    /// - `custom_catalog_rates`: `provider_id`, `model_id`, and at least one rate or tier.
    /// - `custom_model`: `provider_id`, `model_id`, `non_cached_input_mtok`, and `output_mtok`.
    ///
    /// Provider and model IDs are stored lowercase and match catalog IDs regardless of case.
    /// Catalog rules must name a provider or model in the public pricing catalog. An organization
    /// can have one rule per provider, model, and service tier, one `multiplier_for_provider` rule
    /// per provider, and at most 500 rules. Request bodies are limited to 64 KiB.
    ///
    /// The response can include `warnings`. For example, a `custom_model` rule whose model the
    /// catalog already prices under another ID replaces that price, and a `custom_catalog_rates`
    /// rule that sets base input or output rates without `extra_tiers` on a model with public
    /// long-context tiers also applies those rates to long-context spans.
    pub async fn create_llm_obs_custom_pricing_rule_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsCustomPricingRuleCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsCustomPricingRuleResponse>,
        datadog::Error<CreateLLMObsCustomPricingRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_custom_pricing_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_llm_obs_custom_pricing_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/custom-pricing/rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsCustomPricingRuleResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsCustomPricingRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new Agent Observability dataset within the specified project.
    pub async fn create_llm_obs_dataset(
        &self,
        project_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetResponse,
        datadog::Error<CreateLLMObsDatasetError>,
    > {
        match self
            .create_llm_obs_dataset_with_http_info(project_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a new Agent Observability dataset within the specified project.
    pub async fn create_llm_obs_dataset_with_http_info(
        &self,
        project_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetResponse>,
        datadog::Error<CreateLLMObsDatasetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_dataset";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Append one or more records to an Agent Observability dataset.
    pub async fn create_llm_obs_dataset_records(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRecordsRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse,
        datadog::Error<CreateLLMObsDatasetRecordsError>,
    > {
        match self
            .create_llm_obs_dataset_records_with_http_info(project_id, dataset_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Append one or more records to an Agent Observability dataset.
    pub async fn create_llm_obs_dataset_records_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRecordsRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse>,
        datadog::Error<CreateLLMObsDatasetRecordsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_dataset_records";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/records",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsDatasetRecordsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new Agent Observability experiment.
    pub async fn create_llm_obs_experiment(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentResponse,
        datadog::Error<CreateLLMObsExperimentError>,
    > {
        match self.create_llm_obs_experiment_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a new Agent Observability experiment.
    pub async fn create_llm_obs_experiment_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentResponse>,
        datadog::Error<CreateLLMObsExperimentError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_experiment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experiments",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsExperimentResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsExperimentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Push spans and metrics for an Agent Observability experiment.
    pub async fn create_llm_obs_experiment_events(
        &self,
        experiment_id: String,
        body: crate::datadogV2::model::LLMObsExperimentEventsRequest,
    ) -> Result<(), datadog::Error<CreateLLMObsExperimentEventsError>> {
        match self
            .create_llm_obs_experiment_events_with_http_info(experiment_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Push spans and metrics for an Agent Observability experiment.
    pub async fn create_llm_obs_experiment_events_with_http_info(
        &self,
        experiment_id: String,
        body: crate::datadogV2::model::LLMObsExperimentEventsRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<CreateLLMObsExperimentEventsError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_experiment_events";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experiments/{experiment_id}/events",
            local_configuration.get_operation_host(local_operation_id),
            experiment_id = datadog::urlencode(experiment_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<CreateLLMObsExperimentEventsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Run an LLM inference request through the specified integration and account, returning the model response and token usage.
    pub async fn create_llm_obs_integration_inference(
        &self,
        integration: crate::datadogV2::model::LLMObsIntegrationName,
        account_id: String,
        body: crate::datadogV2::model::LLMObsIntegrationInferenceRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsIntegrationInferenceResponse,
        datadog::Error<CreateLLMObsIntegrationInferenceError>,
    > {
        match self
            .create_llm_obs_integration_inference_with_http_info(integration, account_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Run an LLM inference request through the specified integration and account, returning the model response and token usage.
    pub async fn create_llm_obs_integration_inference_with_http_info(
        &self,
        integration: crate::datadogV2::model::LLMObsIntegrationName,
        account_id: String,
        body: crate::datadogV2::model::LLMObsIntegrationInferenceRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsIntegrationInferenceResponse>,
        datadog::Error<CreateLLMObsIntegrationInferenceError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_integration_inference";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/integrations/{integration}/{account_id}/inference",
            local_configuration.get_operation_host(local_operation_id),
            integration = datadog::urlencode(integration.to_string()),
            account_id = datadog::urlencode(account_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsIntegrationInferenceResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsIntegrationInferenceError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new Agent Observability project. Returns the existing project if a name conflict occurs.
    pub async fn create_llm_obs_project(
        &self,
        body: crate::datadogV2::model::LLMObsProjectRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsProjectResponse,
        datadog::Error<CreateLLMObsProjectError>,
    > {
        match self.create_llm_obs_project_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a new Agent Observability project. Returns the existing project if a name conflict occurs.
    pub async fn create_llm_obs_project_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsProjectRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsProjectResponse>,
        datadog::Error<CreateLLMObsProjectError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_project";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/projects",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsProjectResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsProjectError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new prompt (and its first version) in the Agent Observability prompt registry.
    ///
    /// > **Preview**: Prompt composition is available in Preview. To request access, contact [Datadog Support](<https://docs.datadoghq.com/help/>) or your Customer Success Manager.
    pub async fn create_llm_obs_prompt(
        &self,
        body: crate::datadogV2::model::LLMObsCreatePromptRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsCreatePromptResponse,
        datadog::Error<CreateLLMObsPromptError>,
    > {
        match self.create_llm_obs_prompt_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a new prompt (and its first version) in the Agent Observability prompt registry.
    ///
    /// > **Preview**: Prompt composition is available in Preview. To request access, contact [Datadog Support](<https://docs.datadoghq.com/help/>) or your Customer Success Manager.
    pub async fn create_llm_obs_prompt_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsCreatePromptRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsCreatePromptResponse>,
        datadog::Error<CreateLLMObsPromptError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_prompt";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsCreatePromptResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsPromptError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new version of an existing Agent Observability prompt.
    ///
    /// > **Preview**: Prompt composition is available in Preview. To request access, contact [Datadog Support](<https://docs.datadoghq.com/help/>) or your Customer Success Manager.
    pub async fn create_llm_obs_prompt_version(
        &self,
        prompt_id: String,
        body: crate::datadogV2::model::LLMObsCreatePromptVersionRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsPromptVersionResponse,
        datadog::Error<CreateLLMObsPromptVersionError>,
    > {
        match self
            .create_llm_obs_prompt_version_with_http_info(prompt_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a new version of an existing Agent Observability prompt.
    ///
    /// > **Preview**: Prompt composition is available in Preview. To request access, contact [Datadog Support](<https://docs.datadoghq.com/help/>) or your Customer Success Manager.
    pub async fn create_llm_obs_prompt_version_with_http_info(
        &self,
        prompt_id: String,
        body: crate::datadogV2::model::LLMObsCreatePromptVersionRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPromptVersionResponse>,
        datadog::Error<CreateLLMObsPromptVersionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_llm_obs_prompt_version";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts/{prompt_id}/versions",
            local_configuration.get_operation_host(local_operation_id),
            prompt_id = datadog::urlencode(prompt_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPromptVersionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<CreateLLMObsPromptVersionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete an annotation queue by its ID.
    pub async fn delete_llm_obs_annotation_queue(
        &self,
        queue_id: String,
    ) -> Result<(), datadog::Error<DeleteLLMObsAnnotationQueueError>> {
        match self
            .delete_llm_obs_annotation_queue_with_http_info(queue_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete an annotation queue by its ID.
    pub async fn delete_llm_obs_annotation_queue_with_http_info(
        &self,
        queue_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsAnnotationQueueError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_annotation_queue";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsAnnotationQueueError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one or more interactions from an annotation queue.
    pub async fn delete_llm_obs_annotation_queue_interactions(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsDeleteAnnotationQueueInteractionsRequest,
    ) -> Result<(), datadog::Error<DeleteLLMObsAnnotationQueueInteractionsError>> {
        match self
            .delete_llm_obs_annotation_queue_interactions_with_http_info(queue_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete one or more interactions from an annotation queue.
    pub async fn delete_llm_obs_annotation_queue_interactions_with_http_info(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsDeleteAnnotationQueueInteractionsRequest,
    ) -> Result<
        datadog::ResponseContent<()>,
        datadog::Error<DeleteLLMObsAnnotationQueueInteractionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_annotation_queue_interactions";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/interactions/delete",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsAnnotationQueueInteractionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one or more annotations from an annotation queue.
    pub async fn delete_llm_obs_annotations(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsDeleteAnnotationsRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsDeleteAnnotationsResponse,
        datadog::Error<DeleteLLMObsAnnotationsError>,
    > {
        match self
            .delete_llm_obs_annotations_with_http_info(queue_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Delete one or more annotations from an annotation queue.
    pub async fn delete_llm_obs_annotations_with_http_info(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsDeleteAnnotationsRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDeleteAnnotationsResponse>,
        datadog::Error<DeleteLLMObsAnnotationsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_annotations";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/annotations/delete",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDeleteAnnotationsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<DeleteLLMObsAnnotationsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a custom Agent Observability evaluator configuration by its name.
    pub async fn delete_llm_obs_custom_eval_config(
        &self,
        eval_name: String,
    ) -> Result<(), datadog::Error<DeleteLLMObsCustomEvalConfigError>> {
        match self
            .delete_llm_obs_custom_eval_config_with_http_info(eval_name)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a custom Agent Observability evaluator configuration by its name.
    pub async fn delete_llm_obs_custom_eval_config_with_http_info(
        &self,
        eval_name: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsCustomEvalConfigError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_custom_eval_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/evaluators/custom/{eval_name}",
            local_configuration.get_operation_host(local_operation_id),
            eval_name = datadog::urlencode(eval_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsCustomEvalConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a custom pricing rule. After the rule is deleted, spans are priced at the next matching rule or
    /// the public rate.
    pub async fn delete_llm_obs_custom_pricing_rule(
        &self,
        rule_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DeleteLLMObsCustomPricingRuleError>> {
        match self
            .delete_llm_obs_custom_pricing_rule_with_http_info(rule_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a custom pricing rule. After the rule is deleted, spans are priced at the next matching rule or
    /// the public rate.
    pub async fn delete_llm_obs_custom_pricing_rule_with_http_info(
        &self,
        rule_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsCustomPricingRuleError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_custom_pricing_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_llm_obs_custom_pricing_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/custom-pricing/rules/{rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsCustomPricingRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one or more records from an Agent Observability dataset.
    pub async fn delete_llm_obs_dataset_records(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDeleteDatasetRecordsRequest,
    ) -> Result<(), datadog::Error<DeleteLLMObsDatasetRecordsError>> {
        match self
            .delete_llm_obs_dataset_records_with_http_info(project_id, dataset_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete one or more records from an Agent Observability dataset.
    pub async fn delete_llm_obs_dataset_records_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDeleteDatasetRecordsRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsDatasetRecordsError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_dataset_records";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/records/delete",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsDatasetRecordsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one or more Agent Observability datasets within the specified project.
    pub async fn delete_llm_obs_datasets(
        &self,
        project_id: String,
        body: crate::datadogV2::model::LLMObsDeleteDatasetsRequest,
    ) -> Result<(), datadog::Error<DeleteLLMObsDatasetsError>> {
        match self
            .delete_llm_obs_datasets_with_http_info(project_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete one or more Agent Observability datasets within the specified project.
    pub async fn delete_llm_obs_datasets_with_http_info(
        &self,
        project_id: String,
        body: crate::datadogV2::model::LLMObsDeleteDatasetsRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsDatasetsError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_datasets";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/delete",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsDatasetsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one or more Agent Observability experiments.
    pub async fn delete_llm_obs_experiments(
        &self,
        body: crate::datadogV2::model::LLMObsDeleteExperimentsRequest,
    ) -> Result<(), datadog::Error<DeleteLLMObsExperimentsError>> {
        match self.delete_llm_obs_experiments_with_http_info(body).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete one or more Agent Observability experiments.
    pub async fn delete_llm_obs_experiments_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsDeleteExperimentsRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsExperimentsError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_experiments";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experiments/delete",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsExperimentsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a patterns configuration by its ID.
    pub async fn delete_llm_obs_patterns_config(
        &self,
        config_id: String,
    ) -> Result<(), datadog::Error<DeleteLLMObsPatternsConfigError>> {
        match self
            .delete_llm_obs_patterns_config_with_http_info(config_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a patterns configuration by its ID.
    pub async fn delete_llm_obs_patterns_config_with_http_info(
        &self,
        config_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsPatternsConfigError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_patterns_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-configs/{config_id}",
            local_configuration.get_operation_host(local_operation_id),
            config_id = datadog::urlencode(config_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsPatternsConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one or more Agent Observability projects.
    pub async fn delete_llm_obs_projects(
        &self,
        body: crate::datadogV2::model::LLMObsDeleteProjectsRequest,
    ) -> Result<(), datadog::Error<DeleteLLMObsProjectsError>> {
        match self.delete_llm_obs_projects_with_http_info(body).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete one or more Agent Observability projects.
    pub async fn delete_llm_obs_projects_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsDeleteProjectsRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteLLMObsProjectsError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_projects";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/projects/delete",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteLLMObsProjectsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Soft-delete an Agent Observability prompt. The prompt's version rows are retained, but they are no longer accessible through the public prompt registry endpoints.
    pub async fn delete_llm_obs_prompt(
        &self,
        prompt_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsDeletedPromptResponse,
        datadog::Error<DeleteLLMObsPromptError>,
    > {
        match self.delete_llm_obs_prompt_with_http_info(prompt_id).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Soft-delete an Agent Observability prompt. The prompt's version rows are retained, but they are no longer accessible through the public prompt registry endpoints.
    pub async fn delete_llm_obs_prompt_with_http_info(
        &self,
        prompt_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDeletedPromptResponse>,
        datadog::Error<DeleteLLMObsPromptError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_llm_obs_prompt";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts/{prompt_id}",
            local_configuration.get_operation_host(local_operation_id),
            prompt_id = datadog::urlencode(prompt_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDeletedPromptResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<DeleteLLMObsPromptError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Download the contents of a dataset as a CSV file. The download is streamed and includes one row per dataset record.
    pub async fn export_llm_obs_dataset(
        &self,
        project_id: String,
        dataset_id: String,
        params: ExportLLMObsDatasetOptionalParams,
    ) -> Result<String, datadog::Error<ExportLLMObsDatasetError>> {
        match self
            .export_llm_obs_dataset_with_http_info(project_id, dataset_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Download the contents of a dataset as a CSV file. The download is streamed and includes one row per dataset record.
    pub async fn export_llm_obs_dataset_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        params: ExportLLMObsDatasetOptionalParams,
    ) -> Result<datadog::ResponseContent<String>, datadog::Error<ExportLLMObsDatasetError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.export_llm_obs_dataset";

        // unbox and build optional parameters
        let format = params.format;
        let version = params.version;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/export",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = format {
            local_req_builder =
                local_req_builder.query(&[("format", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = version {
            local_req_builder =
                local_req_builder.query(&[("version", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content.clone(),
                entity: Some(local_content),
            })
        } else {
            let local_entity: Option<ExportLLMObsDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve an interaction, its annotations, and a page of related events from an annotation queue.
    pub async fn get_llm_obs_annotated_interaction(
        &self,
        queue_id: String,
        interaction_id: String,
        params: GetLLMObsAnnotatedInteractionOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotatedInteractionResponse,
        datadog::Error<GetLLMObsAnnotatedInteractionError>,
    > {
        match self
            .get_llm_obs_annotated_interaction_with_http_info(queue_id, interaction_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    pub fn get_llm_obs_annotated_interaction_with_pagination(
        &self,
        queue_id: String,
        interaction_id: String,
        mut params: GetLLMObsAnnotatedInteractionOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::LLMObsAnnotatedInteractionEvent,
            datadog::Error<GetLLMObsAnnotatedInteractionError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i32 = 10;
            if params.limit.is_none() {
                params.limit = Some(page_size);
            } else {
                page_size = params.limit.unwrap().clone();
            }
            loop {
                let resp = self.get_llm_obs_annotated_interaction( queue_id.clone(), interaction_id.clone(),params.clone()).await?;

                let r = resp.data.attributes.events;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(next_cursor) = resp.data.attributes.next_cursor else { break };

                params.cursor = Some(next_cursor);
            }
        }
    }

    /// Retrieve an interaction, its annotations, and a page of related events from an annotation queue.
    pub async fn get_llm_obs_annotated_interaction_with_http_info(
        &self,
        queue_id: String,
        interaction_id: String,
        params: GetLLMObsAnnotatedInteractionOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotatedInteractionResponse>,
        datadog::Error<GetLLMObsAnnotatedInteractionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_annotated_interaction";

        // unbox and build optional parameters
        let limit = params.limit;
        let cursor = params.cursor;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/annotated-interactions/{interaction_id}",
            local_configuration.get_operation_host(local_operation_id), queue_id=
            datadog::urlencode(queue_id)
            , interaction_id=
            datadog::urlencode(interaction_id)
            );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = limit {
            local_req_builder =
                local_req_builder.query(&[("limit", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = cursor {
            local_req_builder =
                local_req_builder.query(&[("cursor", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsAnnotatedInteractionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsAnnotatedInteractionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve all interactions (traces and sessions) and their annotations for a given annotation queue.
    pub async fn get_llm_obs_annotated_interactions(
        &self,
        queue_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotatedInteractionsResponse,
        datadog::Error<GetLLMObsAnnotatedInteractionsError>,
    > {
        match self
            .get_llm_obs_annotated_interactions_with_http_info(queue_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve all interactions (traces and sessions) and their annotations for a given annotation queue.
    pub async fn get_llm_obs_annotated_interactions_with_http_info(
        &self,
        queue_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotatedInteractionsResponse>,
        datadog::Error<GetLLMObsAnnotatedInteractionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_annotated_interactions";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/annotated-interactions",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsAnnotatedInteractionsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsAnnotatedInteractionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns annotated interactions across all annotation queues for the given content IDs.
    /// Results include queue metadata (ID and name) for each interaction.
    pub async fn get_llm_obs_annotated_interactions_by_trace_i_ds(
        &self,
        content_ids: Vec<String>,
        params: GetLLMObsAnnotatedInteractionsByTraceIDsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotatedInteractionsByTraceResponse,
        datadog::Error<GetLLMObsAnnotatedInteractionsByTraceIDsError>,
    > {
        match self
            .get_llm_obs_annotated_interactions_by_trace_i_ds_with_http_info(content_ids, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Returns annotated interactions across all annotation queues for the given content IDs.
    /// Results include queue metadata (ID and name) for each interaction.
    pub async fn get_llm_obs_annotated_interactions_by_trace_i_ds_with_http_info(
        &self,
        content_ids: Vec<String>,
        params: GetLLMObsAnnotatedInteractionsByTraceIDsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::LLMObsAnnotatedInteractionsByTraceResponse,
        >,
        datadog::Error<GetLLMObsAnnotatedInteractionsByTraceIDsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_annotated_interactions_by_trace_i_ds";

        // unbox and build optional parameters
        let offset = params.offset;
        let limit = params.limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotated-interactions",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[(
            "contentIds",
            &content_ids
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<String>>()
                .join(",")
                .to_string(),
        )]);
        if let Some(ref local_query_param) = offset {
            local_req_builder =
                local_req_builder.query(&[("offset", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = limit {
            local_req_builder =
                local_req_builder.query(&[("limit", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsAnnotatedInteractionsByTraceResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsAnnotatedInteractionsByTraceIDsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve the label schema for a given annotation queue.
    pub async fn get_llm_obs_annotation_queue_label_schema(
        &self,
        queue_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaResponse,
        datadog::Error<GetLLMObsAnnotationQueueLabelSchemaError>,
    > {
        match self
            .get_llm_obs_annotation_queue_label_schema_with_http_info(queue_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve the label schema for a given annotation queue.
    pub async fn get_llm_obs_annotation_queue_label_schema_with_http_info(
        &self,
        queue_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaResponse>,
        datadog::Error<GetLLMObsAnnotationQueueLabelSchemaError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_annotation_queue_label_schema";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/label-schema",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsAnnotationQueueLabelSchemaError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve a custom Agent Observability evaluator configuration by its name.
    pub async fn get_llm_obs_custom_eval_config(
        &self,
        eval_name: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsCustomEvalConfigResponse,
        datadog::Error<GetLLMObsCustomEvalConfigError>,
    > {
        match self
            .get_llm_obs_custom_eval_config_with_http_info(eval_name)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve a custom Agent Observability evaluator configuration by its name.
    pub async fn get_llm_obs_custom_eval_config_with_http_info(
        &self,
        eval_name: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsCustomEvalConfigResponse>,
        datadog::Error<GetLLMObsCustomEvalConfigError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_custom_eval_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/evaluators/custom/{eval_name}",
            local_configuration.get_operation_host(local_operation_id),
            eval_name = datadog::urlencode(eval_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsCustomEvalConfigResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsCustomEvalConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve the draft state of a dataset, including whether it is currently locked for editing and which user holds the lock.
    pub async fn get_llm_obs_dataset_draft_state(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetDraftStateResponse,
        datadog::Error<GetLLMObsDatasetDraftStateError>,
    > {
        match self
            .get_llm_obs_dataset_draft_state_with_http_info(project_id, dataset_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve the draft state of a dataset, including whether it is currently locked for editing and which user holds the lock.
    pub async fn get_llm_obs_dataset_draft_state_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetDraftStateResponse>,
        datadog::Error<GetLLMObsDatasetDraftStateError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_dataset_draft_state";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/draft_state",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetDraftStateResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsDatasetDraftStateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve the patterns configuration for the organization.
    pub async fn get_llm_obs_patterns_config(
        &self,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsConfigResponse,
        datadog::Error<GetLLMObsPatternsConfigError>,
    > {
        match self.get_llm_obs_patterns_config_with_http_info().await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve the patterns configuration for the organization.
    pub async fn get_llm_obs_patterns_config_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsConfigResponse>,
        datadog::Error<GetLLMObsPatternsConfigError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_patterns_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-configs/latest",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsConfigResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsPatternsConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve the status and step-by-step progress of the current or most recent
    /// patterns run for a configuration.
    pub async fn get_llm_obs_patterns_run_status(
        &self,
        config_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsRunStatusResponse,
        datadog::Error<GetLLMObsPatternsRunStatusError>,
    > {
        match self
            .get_llm_obs_patterns_run_status_with_http_info(config_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve the status and step-by-step progress of the current or most recent
    /// patterns run for a configuration.
    pub async fn get_llm_obs_patterns_run_status_with_http_info(
        &self,
        config_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsRunStatusResponse>,
        datadog::Error<GetLLMObsPatternsRunStatusError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_patterns_run_status";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-runs/status",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("config_id", &config_id.to_string())]);

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsRunStatusResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsPatternsRunStatusError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the latest version of an Agent Observability prompt by prompt ID.
    pub async fn get_llm_obs_prompt(
        &self,
        prompt_id: String,
        params: GetLLMObsPromptOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsPromptSDKResponse,
        datadog::Error<GetLLMObsPromptError>,
    > {
        match self
            .get_llm_obs_prompt_with_http_info(prompt_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get the latest version of an Agent Observability prompt by prompt ID.
    pub async fn get_llm_obs_prompt_with_http_info(
        &self,
        prompt_id: String,
        params: GetLLMObsPromptOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPromptSDKResponse>,
        datadog::Error<GetLLMObsPromptError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_prompt";

        // unbox and build optional parameters
        let label = params.label;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts/{prompt_id}",
            local_configuration.get_operation_host(local_operation_id),
            prompt_id = datadog::urlencode(prompt_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = label {
            local_req_builder =
                local_req_builder.query(&[("label", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPromptSDKResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsPromptError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the full template and configuration of a single, specific version of an Agent Observability prompt.
    pub async fn get_llm_obs_prompt_version(
        &self,
        prompt_id: String,
        version: i64,
    ) -> Result<
        crate::datadogV2::model::LLMObsPromptVersionResponse,
        datadog::Error<GetLLMObsPromptVersionError>,
    > {
        match self
            .get_llm_obs_prompt_version_with_http_info(prompt_id, version)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get the full template and configuration of a single, specific version of an Agent Observability prompt.
    pub async fn get_llm_obs_prompt_version_with_http_info(
        &self,
        prompt_id: String,
        version: i64,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPromptVersionResponse>,
        datadog::Error<GetLLMObsPromptVersionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_llm_obs_prompt_version";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts/{prompt_id}/versions/{version}",
            local_configuration.get_operation_host(local_operation_id),
            prompt_id = datadog::urlencode(prompt_id),
            version = version
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPromptVersionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetLLMObsPromptVersionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List annotation queues. Optionally filter by project ID or queue IDs. These parameters are mutually exclusive.
    /// If neither is provided, all queues in the organization are returned.
    pub async fn list_llm_obs_annotation_queues(
        &self,
        params: ListLLMObsAnnotationQueuesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotationQueuesResponse,
        datadog::Error<ListLLMObsAnnotationQueuesError>,
    > {
        match self
            .list_llm_obs_annotation_queues_with_http_info(params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List annotation queues. Optionally filter by project ID or queue IDs. These parameters are mutually exclusive.
    /// If neither is provided, all queues in the organization are returned.
    pub async fn list_llm_obs_annotation_queues_with_http_info(
        &self,
        params: ListLLMObsAnnotationQueuesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotationQueuesResponse>,
        datadog::Error<ListLLMObsAnnotationQueuesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_annotation_queues";

        // unbox and build optional parameters
        let project_id = params.project_id;
        let queue_ids = params.queue_ids;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = project_id {
            local_req_builder =
                local_req_builder.query(&[("projectId", &local_query_param.to_string())]);
        };
        if let Some(ref local) = queue_ids {
            for param in local {
                local_req_builder = local_req_builder.query(&[("queueIds", &param.to_string())]);
            }
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsAnnotationQueuesResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsAnnotationQueuesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all custom Agent Observability evaluator configurations for the organization.
    pub async fn list_llm_obs_custom_eval_configs(
        &self,
    ) -> Result<
        crate::datadogV2::model::LLMObsCustomEvalConfigListResponse,
        datadog::Error<ListLLMObsCustomEvalConfigsError>,
    > {
        match self.list_llm_obs_custom_eval_configs_with_http_info().await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all custom Agent Observability evaluator configurations for the organization.
    pub async fn list_llm_obs_custom_eval_configs_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsCustomEvalConfigListResponse>,
        datadog::Error<ListLLMObsCustomEvalConfigsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_custom_eval_configs";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/evaluators/custom",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsCustomEvalConfigListResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsCustomEvalConfigsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Search the public pricing catalog for models that a custom pricing rule can name, joined
    /// with the organization's rules. Each model includes its public pricing tiers, the
    /// organization's `custom_catalog_rates` or `multiplier_for_model` rule for it (`model_rule`),
    /// and the organization's `multiplier_for_provider` rule for its provider (`provider_rule`).
    ///
    /// Set `provider_id`, `model_id`, or both to search. `model_id` is a fuzzy query, and
    /// `provider_id` scopes the search to that provider. With neither set, the whole catalog is
    /// listed. Results are paginated with `page[cursor]` and `page[limit]`.
    pub async fn list_llm_obs_custom_pricing_catalog(
        &self,
        params: ListLLMObsCustomPricingCatalogOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsCustomPricingCatalogResponse,
        datadog::Error<ListLLMObsCustomPricingCatalogError>,
    > {
        match self
            .list_llm_obs_custom_pricing_catalog_with_http_info(params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Search the public pricing catalog for models that a custom pricing rule can name, joined
    /// with the organization's rules. Each model includes its public pricing tiers, the
    /// organization's `custom_catalog_rates` or `multiplier_for_model` rule for it (`model_rule`),
    /// and the organization's `multiplier_for_provider` rule for its provider (`provider_rule`).
    ///
    /// Set `provider_id`, `model_id`, or both to search. `model_id` is a fuzzy query, and
    /// `provider_id` scopes the search to that provider. With neither set, the whole catalog is
    /// listed. Results are paginated with `page[cursor]` and `page[limit]`.
    pub async fn list_llm_obs_custom_pricing_catalog_with_http_info(
        &self,
        params: ListLLMObsCustomPricingCatalogOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsCustomPricingCatalogResponse>,
        datadog::Error<ListLLMObsCustomPricingCatalogError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_custom_pricing_catalog";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_llm_obs_custom_pricing_catalog' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let provider_id = params.provider_id;
        let model_id = params.model_id;
        let page_cursor = params.page_cursor;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/custom-pricing/catalog",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = provider_id {
            local_req_builder =
                local_req_builder.query(&[("provider_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = model_id {
            local_req_builder =
                local_req_builder.query(&[("model_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsCustomPricingCatalogResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsCustomPricingCatalogError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the organization's custom pricing rules. Custom pricing rules replace or scale the
    /// public model rates that Agent Observability uses to estimate span costs. Each rule includes
    /// its `status`: `unmatched` rules name a provider or model that is no longer in the public
    /// pricing catalog, so no span resolves to them.
    pub async fn list_llm_obs_custom_pricing_rules(
        &self,
    ) -> Result<
        crate::datadogV2::model::LLMObsCustomPricingRulesResponse,
        datadog::Error<ListLLMObsCustomPricingRulesError>,
    > {
        match self
            .list_llm_obs_custom_pricing_rules_with_http_info()
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the organization's custom pricing rules. Custom pricing rules replace or scale the
    /// public model rates that Agent Observability uses to estimate span costs. Each rule includes
    /// its `status`: `unmatched` rules name a provider or model that is no longer in the public
    /// pricing catalog, so no span resolves to them.
    pub async fn list_llm_obs_custom_pricing_rules_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsCustomPricingRulesResponse>,
        datadog::Error<ListLLMObsCustomPricingRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_custom_pricing_rules";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_llm_obs_custom_pricing_rules' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/custom-pricing/rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsCustomPricingRulesResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsCustomPricingRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all records in an Agent Observability dataset, sorted by creation date, newest first.
    pub async fn list_llm_obs_dataset_records(
        &self,
        project_id: String,
        dataset_id: String,
        params: ListLLMObsDatasetRecordsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetRecordsListResponse,
        datadog::Error<ListLLMObsDatasetRecordsError>,
    > {
        match self
            .list_llm_obs_dataset_records_with_http_info(project_id, dataset_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all records in an Agent Observability dataset, sorted by creation date, newest first.
    pub async fn list_llm_obs_dataset_records_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        params: ListLLMObsDatasetRecordsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetRecordsListResponse>,
        datadog::Error<ListLLMObsDatasetRecordsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_dataset_records";

        // unbox and build optional parameters
        let filter_version = params.filter_version;
        let page_cursor = params.page_cursor;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/records",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_version {
            local_req_builder =
                local_req_builder.query(&[("filter[version]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetRecordsListResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsDatasetRecordsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the active versions of a dataset. A version is created each time a dataset is referenced by an experiment run.
    pub async fn list_llm_obs_dataset_versions(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetVersionsResponse,
        datadog::Error<ListLLMObsDatasetVersionsError>,
    > {
        match self
            .list_llm_obs_dataset_versions_with_http_info(project_id, dataset_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the active versions of a dataset. A version is created each time a dataset is referenced by an experiment run.
    pub async fn list_llm_obs_dataset_versions_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetVersionsResponse>,
        datadog::Error<ListLLMObsDatasetVersionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_dataset_versions";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/versions",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetVersionsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsDatasetVersionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all Agent Observability datasets for a project, sorted by creation date, newest first.
    pub async fn list_llm_obs_datasets(
        &self,
        project_id: String,
        params: ListLLMObsDatasetsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetsResponse,
        datadog::Error<ListLLMObsDatasetsError>,
    > {
        match self
            .list_llm_obs_datasets_with_http_info(project_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all Agent Observability datasets for a project, sorted by creation date, newest first.
    pub async fn list_llm_obs_datasets_with_http_info(
        &self,
        project_id: String,
        params: ListLLMObsDatasetsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetsResponse>,
        datadog::Error<ListLLMObsDatasetsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_datasets";

        // unbox and build optional parameters
        let filter_name = params.filter_name;
        let filter_id = params.filter_id;
        let page_cursor = params.page_cursor;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_name {
            local_req_builder =
                local_req_builder.query(&[("filter[name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_id {
            local_req_builder =
                local_req_builder.query(&[("filter[id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsDatasetsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve spans and experiment-level summary metrics for a given experiment with cursor-based pagination.
    pub async fn list_llm_obs_experiment_events(
        &self,
        experiment_id: String,
        params: ListLLMObsExperimentEventsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentEventsV2Response,
        datadog::Error<ListLLMObsExperimentEventsError>,
    > {
        match self
            .list_llm_obs_experiment_events_with_http_info(experiment_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve spans and experiment-level summary metrics for a given experiment with cursor-based pagination.
    pub async fn list_llm_obs_experiment_events_with_http_info(
        &self,
        experiment_id: String,
        params: ListLLMObsExperimentEventsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentEventsV2Response>,
        datadog::Error<ListLLMObsExperimentEventsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_experiment_events";

        // unbox and build optional parameters
        let page_limit = params.page_limit;
        let page_cursor = params.page_cursor;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v3/experiments/{experiment_id}/events",
            local_configuration.get_operation_host(local_operation_id),
            experiment_id = datadog::urlencode(experiment_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsExperimentEventsV2Response>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsExperimentEventsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve spans with their evaluation metrics for a given experiment. Returns spans only, with no summary metrics and no pagination. Deprecated in favor of `ListLLMObsExperimentEventsV3`.
    pub async fn list_llm_obs_experiment_events_v1(
        &self,
        experiment_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentSpansResponse,
        datadog::Error<ListLLMObsExperimentEventsV1Error>,
    > {
        match self
            .list_llm_obs_experiment_events_v1_with_http_info(experiment_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve spans with their evaluation metrics for a given experiment. Returns spans only, with no summary metrics and no pagination. Deprecated in favor of `ListLLMObsExperimentEventsV3`.
    pub async fn list_llm_obs_experiment_events_v1_with_http_info(
        &self,
        experiment_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentSpansResponse>,
        datadog::Error<ListLLMObsExperimentEventsV1Error>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_experiment_events_v1";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experiments/{experiment_id}/events",
            local_configuration.get_operation_host(local_operation_id),
            experiment_id = datadog::urlencode(experiment_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsExperimentSpansResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsExperimentEventsV1Error> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve spans and experiment-level summary metrics for a given experiment. Returns the full events payload without pagination. Deprecated: use `ListLLMObsExperimentEventsV3` instead.
    pub async fn list_llm_obs_experiment_events_v2(
        &self,
        experiment_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentEventsV2Response,
        datadog::Error<ListLLMObsExperimentEventsV2Error>,
    > {
        match self
            .list_llm_obs_experiment_events_v2_with_http_info(experiment_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve spans and experiment-level summary metrics for a given experiment. Returns the full events payload without pagination. Deprecated: use `ListLLMObsExperimentEventsV3` instead.
    pub async fn list_llm_obs_experiment_events_v2_with_http_info(
        &self,
        experiment_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentEventsV2Response>,
        datadog::Error<ListLLMObsExperimentEventsV2Error>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_experiment_events_v2";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v2/experiments/{experiment_id}/events",
            local_configuration.get_operation_host(local_operation_id),
            experiment_id = datadog::urlencode(experiment_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsExperimentEventsV2Response>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsExperimentEventsV2Error> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all Agent Observability experiments sorted by creation date, newest first.
    pub async fn list_llm_obs_experiments(
        &self,
        params: ListLLMObsExperimentsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentsResponse,
        datadog::Error<ListLLMObsExperimentsError>,
    > {
        match self.list_llm_obs_experiments_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all Agent Observability experiments sorted by creation date, newest first.
    pub async fn list_llm_obs_experiments_with_http_info(
        &self,
        params: ListLLMObsExperimentsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentsResponse>,
        datadog::Error<ListLLMObsExperimentsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_experiments";

        // unbox and build optional parameters
        let filter_project_id = params.filter_project_id;
        let filter_dataset_id = params.filter_dataset_id;
        let filter_id = params.filter_id;
        let filter_name = params.filter_name;
        let filter_experiment = params.filter_experiment;
        let filter_metadata = params.filter_metadata;
        let filter_parent_experiment_id = params.filter_parent_experiment_id;
        let filter_is_deleted = params.filter_is_deleted;
        let include_user_data = params.include_user_data;
        let include_dataset_names = params.include_dataset_names;
        let page_cursor = params.page_cursor;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experiments",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_project_id {
            local_req_builder =
                local_req_builder.query(&[("filter[project_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_dataset_id {
            local_req_builder =
                local_req_builder.query(&[("filter[dataset_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_id {
            local_req_builder =
                local_req_builder.query(&[("filter[id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_name {
            local_req_builder =
                local_req_builder.query(&[("filter[name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_experiment {
            local_req_builder =
                local_req_builder.query(&[("filter[experiment]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_metadata {
            local_req_builder =
                local_req_builder.query(&[("filter[metadata]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_parent_experiment_id {
            local_req_builder = local_req_builder.query(&[(
                "filter[parent_experiment_id]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_is_deleted {
            local_req_builder =
                local_req_builder.query(&[("filter[is_deleted]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_user_data {
            local_req_builder =
                local_req_builder.query(&[("include[user_data]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_dataset_names {
            local_req_builder = local_req_builder
                .query(&[("include[dataset_names]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsExperimentsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsExperimentsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve the list of configured accounts for the specified LLM provider integration.
    pub async fn list_llm_obs_integration_accounts(
        &self,
        integration: crate::datadogV2::model::LLMObsIntegrationName,
    ) -> Result<
        Vec<crate::datadogV2::model::LLMObsIntegrationAccount>,
        datadog::Error<ListLLMObsIntegrationAccountsError>,
    > {
        match self
            .list_llm_obs_integration_accounts_with_http_info(integration)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve the list of configured accounts for the specified LLM provider integration.
    pub async fn list_llm_obs_integration_accounts_with_http_info(
        &self,
        integration: crate::datadogV2::model::LLMObsIntegrationName,
    ) -> Result<
        datadog::ResponseContent<Vec<crate::datadogV2::model::LLMObsIntegrationAccount>>,
        datadog::Error<ListLLMObsIntegrationAccountsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_integration_accounts";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/integrations/{integration}/accounts",
            local_configuration.get_operation_host(local_operation_id),
            integration = datadog::urlencode(integration.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<Vec<crate::datadogV2::model::LLMObsIntegrationAccount>>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsIntegrationAccountsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve the list of models available for the specified LLM provider integration and account.
    pub async fn list_llm_obs_integration_models(
        &self,
        integration: crate::datadogV2::model::LLMObsIntegrationName,
        account_id: String,
    ) -> Result<
        Vec<crate::datadogV2::model::LLMObsIntegrationModel>,
        datadog::Error<ListLLMObsIntegrationModelsError>,
    > {
        match self
            .list_llm_obs_integration_models_with_http_info(integration, account_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve the list of models available for the specified LLM provider integration and account.
    pub async fn list_llm_obs_integration_models_with_http_info(
        &self,
        integration: crate::datadogV2::model::LLMObsIntegrationName,
        account_id: String,
    ) -> Result<
        datadog::ResponseContent<Vec<crate::datadogV2::model::LLMObsIntegrationModel>>,
        datadog::Error<ListLLMObsIntegrationModelsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_integration_models";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/integrations/{integration}/{account_id}/models",
            local_configuration.get_operation_host(local_operation_id),
            integration = datadog::urlencode(integration.to_string()),
            account_id = datadog::urlencode(account_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<Vec<crate::datadogV2::model::LLMObsIntegrationModel>>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsIntegrationModelsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the data points grouped into a topic. For a parent topic, points from all
    /// of its leaf topics are returned.
    pub async fn list_llm_obs_patterns_clustered_points(
        &self,
        topic_id: String,
        params: ListLLMObsPatternsClusteredPointsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsClusteredPointsResponse,
        datadog::Error<ListLLMObsPatternsClusteredPointsError>,
    > {
        match self
            .list_llm_obs_patterns_clustered_points_with_http_info(topic_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the data points grouped into a topic. For a parent topic, points from all
    /// of its leaf topics are returned.
    pub async fn list_llm_obs_patterns_clustered_points_with_http_info(
        &self,
        topic_id: String,
        params: ListLLMObsPatternsClusteredPointsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsClusteredPointsResponse>,
        datadog::Error<ListLLMObsPatternsClusteredPointsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_patterns_clustered_points";

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_token = params.page_token;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-clustered-points",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("topic_id", &topic_id.to_string())]);
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page_size", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_token {
            local_req_builder =
                local_req_builder.query(&[("page_token", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsPatternsClusteredPointsResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPatternsClusteredPointsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all patterns configurations for the organization.
    pub async fn list_llm_obs_patterns_configs(
        &self,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsConfigsResponse,
        datadog::Error<ListLLMObsPatternsConfigsError>,
    > {
        match self.list_llm_obs_patterns_configs_with_http_info().await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all patterns configurations for the organization.
    pub async fn list_llm_obs_patterns_configs_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsConfigsResponse>,
        datadog::Error<ListLLMObsPatternsConfigsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_patterns_configs";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-configs",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsConfigsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPatternsConfigsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the completed patterns runs for a configuration.
    pub async fn list_llm_obs_patterns_runs(
        &self,
        config_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsRunsResponse,
        datadog::Error<ListLLMObsPatternsRunsError>,
    > {
        match self
            .list_llm_obs_patterns_runs_with_http_info(config_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the completed patterns runs for a configuration.
    pub async fn list_llm_obs_patterns_runs_with_http_info(
        &self,
        config_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsRunsResponse>,
        datadog::Error<ListLLMObsPatternsRunsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_patterns_runs";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-runs",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("config_id", &config_id.to_string())]);

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsRunsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPatternsRunsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all enabled patterns templates.
    pub async fn list_llm_obs_patterns_templates(
        &self,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsTemplatesResponse,
        datadog::Error<ListLLMObsPatternsTemplatesError>,
    > {
        match self.list_llm_obs_patterns_templates_with_http_info().await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all enabled patterns templates.
    pub async fn list_llm_obs_patterns_templates_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsTemplatesResponse>,
        datadog::Error<ListLLMObsPatternsTemplatesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_patterns_templates";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-templates",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsTemplatesResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPatternsTemplatesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the topics discovered by a patterns run. When no run is specified,
    /// the most recent completed run is used.
    pub async fn list_llm_obs_patterns_topics(
        &self,
        config_id: String,
        params: ListLLMObsPatternsTopicsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsTopicsResponse,
        datadog::Error<ListLLMObsPatternsTopicsError>,
    > {
        match self
            .list_llm_obs_patterns_topics_with_http_info(config_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the topics discovered by a patterns run. When no run is specified,
    /// the most recent completed run is used.
    pub async fn list_llm_obs_patterns_topics_with_http_info(
        &self,
        config_id: String,
        params: ListLLMObsPatternsTopicsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsTopicsResponse>,
        datadog::Error<ListLLMObsPatternsTopicsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_patterns_topics";

        // unbox and build optional parameters
        let run_id = params.run_id;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-topics",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("config_id", &config_id.to_string())]);
        if let Some(ref local_query_param) = run_id {
            local_req_builder =
                local_req_builder.query(&[("run_id", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsTopicsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPatternsTopicsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the topics discovered by a patterns run, with the clustered points attached
    /// inline to each leaf topic. When no run is specified, the most recent completed
    /// run is used.
    pub async fn list_llm_obs_patterns_topics_with_clustered_points(
        &self,
        config_id: String,
        params: ListLLMObsPatternsTopicsWithClusteredPointsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsTopicsWithClusteredPointsResponse,
        datadog::Error<ListLLMObsPatternsTopicsWithClusteredPointsError>,
    > {
        match self
            .list_llm_obs_patterns_topics_with_clustered_points_with_http_info(config_id, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the topics discovered by a patterns run, with the clustered points attached
    /// inline to each leaf topic. When no run is specified, the most recent completed
    /// run is used.
    pub async fn list_llm_obs_patterns_topics_with_clustered_points_with_http_info(
        &self,
        config_id: String,
        params: ListLLMObsPatternsTopicsWithClusteredPointsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::LLMObsPatternsTopicsWithClusteredPointsResponse,
        >,
        datadog::Error<ListLLMObsPatternsTopicsWithClusteredPointsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_patterns_topics_with_clustered_points";

        // unbox and build optional parameters
        let run_id = params.run_id;
        let include_metrics = params.include_metrics;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-topics/with-cluster-points",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("config_id", &config_id.to_string())]);
        if let Some(ref local_query_param) = run_id {
            local_req_builder =
                local_req_builder.query(&[("run_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_metrics {
            local_req_builder =
                local_req_builder.query(&[("include_metrics", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsPatternsTopicsWithClusteredPointsResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPatternsTopicsWithClusteredPointsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all Agent Observability projects sorted by creation date, newest first.
    pub async fn list_llm_obs_projects(
        &self,
        params: ListLLMObsProjectsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsProjectsResponse,
        datadog::Error<ListLLMObsProjectsError>,
    > {
        match self.list_llm_obs_projects_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all Agent Observability projects sorted by creation date, newest first.
    pub async fn list_llm_obs_projects_with_http_info(
        &self,
        params: ListLLMObsProjectsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsProjectsResponse>,
        datadog::Error<ListLLMObsProjectsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_projects";

        // unbox and build optional parameters
        let filter_id = params.filter_id;
        let filter_name = params.filter_name;
        let page_cursor = params.page_cursor;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/projects",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_id {
            local_req_builder =
                local_req_builder.query(&[("filter[id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_name {
            local_req_builder =
                local_req_builder.query(&[("filter[name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsProjectsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsProjectsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all versions of an Agent Observability prompt, ordered newest to oldest. If the prompt does not exist, is not registered, or is archived, the response contains an empty list.
    pub async fn list_llm_obs_prompt_versions(
        &self,
        prompt_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsPromptVersionsResponse,
        datadog::Error<ListLLMObsPromptVersionsError>,
    > {
        match self
            .list_llm_obs_prompt_versions_with_http_info(prompt_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all versions of an Agent Observability prompt, ordered newest to oldest. If the prompt does not exist, is not registered, or is archived, the response contains an empty list.
    pub async fn list_llm_obs_prompt_versions_with_http_info(
        &self,
        prompt_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPromptVersionsResponse>,
        datadog::Error<ListLLMObsPromptVersionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_prompt_versions";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts/{prompt_id}/versions",
            local_configuration.get_operation_host(local_operation_id),
            prompt_id = datadog::urlencode(prompt_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPromptVersionsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPromptVersionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List all Agent Observability prompts in the prompt registry for the organization.
    pub async fn list_llm_obs_prompts(
        &self,
        params: ListLLMObsPromptsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::LLMObsPromptsResponse,
        datadog::Error<ListLLMObsPromptsError>,
    > {
        match self.list_llm_obs_prompts_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List all Agent Observability prompts in the prompt registry for the organization.
    pub async fn list_llm_obs_prompts_with_http_info(
        &self,
        params: ListLLMObsPromptsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPromptsResponse>,
        datadog::Error<ListLLMObsPromptsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_prompts";

        // unbox and build optional parameters
        let filter_prompt_id = params.filter_prompt_id;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_prompt_id {
            local_req_builder =
                local_req_builder.query(&[("filter[prompt_id]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPromptsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsPromptsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List Agent Observability spans matching the specified filters. To count, sum, rank, or join spans across many traces, avoid paging through this list when possible: use DDSQL (`ExecuteDdsqlTabularQuery` with the `dd.llm_observability` table function; a scoped application key needs `timeseries_query`) for counts, sums, joins, order within a trace, and time buckets.
    pub async fn list_llm_obs_spans(
        &self,
        params: ListLLMObsSpansOptionalParams,
    ) -> Result<crate::datadogV2::model::LLMObsSpansResponse, datadog::Error<ListLLMObsSpansError>>
    {
        match self.list_llm_obs_spans_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List Agent Observability spans matching the specified filters. To count, sum, rank, or join spans across many traces, avoid paging through this list when possible: use DDSQL (`ExecuteDdsqlTabularQuery` with the `dd.llm_observability` table function; a scoped application key needs `timeseries_query`) for counts, sums, joins, order within a trace, and time buckets.
    pub async fn list_llm_obs_spans_with_http_info(
        &self,
        params: ListLLMObsSpansOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsSpansResponse>,
        datadog::Error<ListLLMObsSpansError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_llm_obs_spans";

        // unbox and build optional parameters
        let filter_from = params.filter_from;
        let filter_to = params.filter_to;
        let filter_query = params.filter_query;
        let filter_span_id = params.filter_span_id;
        let filter_trace_id = params.filter_trace_id;
        let filter_span_kind = params.filter_span_kind;
        let filter_span_name = params.filter_span_name;
        let filter_ml_app = params.filter_ml_app;
        let page_limit = params.page_limit;
        let page_cursor = params.page_cursor;
        let sort = params.sort;
        let include_attachments = params.include_attachments;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/spans/events",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_from {
            local_req_builder =
                local_req_builder.query(&[("filter[from]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_to {
            local_req_builder =
                local_req_builder.query(&[("filter[to]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_span_id {
            local_req_builder =
                local_req_builder.query(&[("filter[span_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_trace_id {
            local_req_builder =
                local_req_builder.query(&[("filter[trace_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_span_kind {
            local_req_builder =
                local_req_builder.query(&[("filter[span_kind]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_span_name {
            local_req_builder =
                local_req_builder.query(&[("filter[span_name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_ml_app {
            local_req_builder =
                local_req_builder.query(&[("filter[ml_app]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_attachments {
            local_req_builder =
                local_req_builder.query(&[("include_attachments", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsSpansResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListLLMObsSpansError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Acquire the draft lock on a dataset for the calling user. The lock prevents other users from concurrently editing the dataset draft.
    pub async fn lock_llm_obs_dataset_draft_state(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetDraftStateResponse,
        datadog::Error<LockLLMObsDatasetDraftStateError>,
    > {
        match self
            .lock_llm_obs_dataset_draft_state_with_http_info(project_id, dataset_id)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Acquire the draft lock on a dataset for the calling user. The lock prevents other users from concurrently editing the dataset draft.
    pub async fn lock_llm_obs_dataset_draft_state_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetDraftStateResponse>,
        datadog::Error<LockLLMObsDatasetDraftStateError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.lock_llm_obs_dataset_draft_state";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/draft_state/lock",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetDraftStateResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<LockLLMObsDatasetDraftStateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Restore a dataset to a previous version. The dataset's current version is bumped, and its records are replaced with the records from the specified prior version.
    pub async fn restore_llm_obs_dataset_version(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRestoreVersionRequest,
    ) -> Result<(), datadog::Error<RestoreLLMObsDatasetVersionError>> {
        match self
            .restore_llm_obs_dataset_version_with_http_info(project_id, dataset_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Restore a dataset to a previous version. The dataset's current version is bumped, and its records are replaced with the records from the specified prior version.
    pub async fn restore_llm_obs_dataset_version_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRestoreVersionRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<RestoreLLMObsDatasetVersionError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.restore_llm_obs_dataset_version";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/restore",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<RestoreLLMObsDatasetVersionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Search across Agent Observability experimentation entities — projects, datasets, dataset records, experiments, and experiment runs — using cursor-based pagination.
    ///
    /// The `filter.scope` field controls which entity types are returned. At least one valid scope must be provided.
    ///
    /// Returns `200 OK` when all results fit in a single page. Returns `206 Partial Content` with a cursor in `meta.after` when additional pages are available.
    pub async fn search_llm_obs_experimentation(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentationSearchRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentationSearchResponse,
        datadog::Error<SearchLLMObsExperimentationError>,
    > {
        match self
            .search_llm_obs_experimentation_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Search across Agent Observability experimentation entities — projects, datasets, dataset records, experiments, and experiment runs — using cursor-based pagination.
    ///
    /// The `filter.scope` field controls which entity types are returned. At least one valid scope must be provided.
    ///
    /// Returns `200 OK` when all results fit in a single page. Returns `206 Partial Content` with a cursor in `meta.after` when additional pages are available.
    pub async fn search_llm_obs_experimentation_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentationSearchRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentationSearchResponse>,
        datadog::Error<SearchLLMObsExperimentationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.search_llm_obs_experimentation";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experimentation/search",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsExperimentationSearchResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<SearchLLMObsExperimentationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Search Agent Observability spans using structured filters in the request body. Use it to read specific spans or traces. To count, sum, rank, or join spans across many traces (for example, conversations with a failed tool call and what they cost), avoid paging through results when possible: use DDSQL (`ExecuteDdsqlTabularQuery` with the `dd.llm_observability` table function; a scoped application key needs `timeseries_query`) for counts, sums, joins, order within a trace, and time buckets. Queryable text fields, including those DDSQL reads, are truncated at 25,600 characters; this endpoint returns the full input and output.
    pub async fn search_llm_obs_spans(
        &self,
        body: crate::datadogV2::model::LLMObsSearchSpansRequest,
    ) -> Result<crate::datadogV2::model::LLMObsSpansResponse, datadog::Error<SearchLLMObsSpansError>>
    {
        match self.search_llm_obs_spans_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Search Agent Observability spans using structured filters in the request body. Use it to read specific spans or traces. To count, sum, rank, or join spans across many traces (for example, conversations with a failed tool call and what they cost), avoid paging through results when possible: use DDSQL (`ExecuteDdsqlTabularQuery` with the `dd.llm_observability` table function; a scoped application key needs `timeseries_query`) for counts, sums, joins, order within a trace, and time buckets. Queryable text fields, including those DDSQL reads, are truncated at 25,600 characters; this endpoint returns the full input and output.
    pub async fn search_llm_obs_spans_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsSearchSpansRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsSpansResponse>,
        datadog::Error<SearchLLMObsSpansError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.search_llm_obs_spans";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/spans/events/search",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsSpansResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<SearchLLMObsSpansError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Search across Agent Observability experimentation entities using offset-based (page-number) pagination.
    /// Use this endpoint when you need total page count or want to navigate to a specific page number.
    ///
    /// The `filter.scope` field controls which entity types are returned. At least one valid scope must be provided.
    pub async fn simple_search_llm_obs_experimentation(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentationSimpleSearchRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentationSimpleSearchResponse,
        datadog::Error<SimpleSearchLLMObsExperimentationError>,
    > {
        match self
            .simple_search_llm_obs_experimentation_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Search across Agent Observability experimentation entities using offset-based (page-number) pagination.
    /// Use this endpoint when you need total page count or want to navigate to a specific page number.
    ///
    /// The `filter.scope` field controls which entity types are returned. At least one valid scope must be provided.
    pub async fn simple_search_llm_obs_experimentation_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsExperimentationSimpleSearchRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::LLMObsExperimentationSimpleSearchResponse,
        >,
        datadog::Error<SimpleSearchLLMObsExperimentationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.simple_search_llm_obs_experimentation";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experimentation/simple-search",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsExperimentationSimpleSearchResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<SimpleSearchLLMObsExperimentationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Start a patterns run for a given configuration. The run executes asynchronously.
    pub async fn trigger_llm_obs_patterns(
        &self,
        body: crate::datadogV2::model::LLMObsPatternsTriggerRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsTriggerResponse,
        datadog::Error<TriggerLLMObsPatternsError>,
    > {
        match self.trigger_llm_obs_patterns_with_http_info(body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Start a patterns run for a given configuration. The run executes asynchronously.
    pub async fn trigger_llm_obs_patterns_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsPatternsTriggerRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsTriggerResponse>,
        datadog::Error<TriggerLLMObsPatternsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.trigger_llm_obs_patterns";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-runs",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsTriggerResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<TriggerLLMObsPatternsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Release the draft lock on a dataset held by the calling user, allowing other users to edit the dataset draft.
    pub async fn unlock_llm_obs_dataset_draft_state(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<(), datadog::Error<UnlockLLMObsDatasetDraftStateError>> {
        match self
            .unlock_llm_obs_dataset_draft_state_with_http_info(project_id, dataset_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Release the draft lock on a dataset held by the calling user, allowing other users to edit the dataset draft.
    pub async fn unlock_llm_obs_dataset_draft_state_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<UnlockLLMObsDatasetDraftStateError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.unlock_llm_obs_dataset_draft_state";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/draft_state/unlock",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<UnlockLLMObsDatasetDraftStateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Partially update an annotation queue. The `name`, `description`,
    /// `annotation_schema`, `reviewer_emails`, `restrict_to_reviewers`, and
    /// `restrict_to_assignees` fields can be updated.
    pub async fn update_llm_obs_annotation_queue(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationQueueUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotationQueueResponse,
        datadog::Error<UpdateLLMObsAnnotationQueueError>,
    > {
        match self
            .update_llm_obs_annotation_queue_with_http_info(queue_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Partially update an annotation queue. The `name`, `description`,
    /// `annotation_schema`, `reviewer_emails`, `restrict_to_reviewers`, and
    /// `restrict_to_assignees` fields can be updated.
    pub async fn update_llm_obs_annotation_queue_with_http_info(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationQueueUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotationQueueResponse>,
        datadog::Error<UpdateLLMObsAnnotationQueueError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_annotation_queue";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsAnnotationQueueResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsAnnotationQueueError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create or replace the label schema for a given annotation queue.
    /// The label schema defines the labels annotators can apply to interactions in the queue.
    /// Label names must be unique within the queue and match the pattern `^[a-zA-Z0-9_-]+$`.
    /// Each label must have a valid type: score, categorical, boolean, or text.
    pub async fn update_llm_obs_annotation_queue_label_schema(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaResponse,
        datadog::Error<UpdateLLMObsAnnotationQueueLabelSchemaError>,
    > {
        match self
            .update_llm_obs_annotation_queue_label_schema_with_http_info(queue_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create or replace the label schema for a given annotation queue.
    /// The label schema defines the labels annotators can apply to interactions in the queue.
    /// Label names must be unique within the queue and match the pattern `^[a-zA-Z0-9_-]+$`.
    /// Each label must have a valid type: score, categorical, boolean, or text.
    pub async fn update_llm_obs_annotation_queue_label_schema_with_http_info(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaResponse>,
        datadog::Error<UpdateLLMObsAnnotationQueueLabelSchemaError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_annotation_queue_label_schema";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/label-schema",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsAnnotationQueueLabelSchemaResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsAnnotationQueueLabelSchemaError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create or update a custom Agent Observability evaluator configuration by its name.
    pub async fn update_llm_obs_custom_eval_config(
        &self,
        eval_name: String,
        body: crate::datadogV2::model::LLMObsCustomEvalConfigUpdateRequest,
    ) -> Result<(), datadog::Error<UpdateLLMObsCustomEvalConfigError>> {
        match self
            .update_llm_obs_custom_eval_config_with_http_info(eval_name, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Create or update a custom Agent Observability evaluator configuration by its name.
    pub async fn update_llm_obs_custom_eval_config_with_http_info(
        &self,
        eval_name: String,
        body: crate::datadogV2::model::LLMObsCustomEvalConfigUpdateRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<UpdateLLMObsCustomEvalConfigError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_custom_eval_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/evaluators/custom/{eval_name}",
            local_configuration.get_operation_host(local_operation_id),
            eval_name = datadog::urlencode(eval_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<UpdateLLMObsCustomEvalConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update a custom pricing rule with a JSON merge patch: a field left out keeps its value, and
    /// `null` clears it. The merged rule is validated the same way as on create.
    /// `rule_type`, `provider_id`, `model_id`, and `service_tier` can't change. To change them,
    /// delete the rule and create a new one. Request bodies are limited to 64 KiB.
    pub async fn update_llm_obs_custom_pricing_rule(
        &self,
        rule_id: uuid::Uuid,
        body: crate::datadogV2::model::LLMObsCustomPricingRuleUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsCustomPricingRuleResponse,
        datadog::Error<UpdateLLMObsCustomPricingRuleError>,
    > {
        match self
            .update_llm_obs_custom_pricing_rule_with_http_info(rule_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Update a custom pricing rule with a JSON merge patch: a field left out keeps its value, and
    /// `null` clears it. The merged rule is validated the same way as on create.
    /// `rule_type`, `provider_id`, `model_id`, and `service_tier` can't change. To change them,
    /// delete the rule and create a new one. Request bodies are limited to 64 KiB.
    pub async fn update_llm_obs_custom_pricing_rule_with_http_info(
        &self,
        rule_id: uuid::Uuid,
        body: crate::datadogV2::model::LLMObsCustomPricingRuleUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsCustomPricingRuleResponse>,
        datadog::Error<UpdateLLMObsCustomPricingRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_custom_pricing_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_llm_obs_custom_pricing_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/custom-pricing/rules/{rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsCustomPricingRuleResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsCustomPricingRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Partially update an existing Agent Observability dataset within the specified project.
    pub async fn update_llm_obs_dataset(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetResponse,
        datadog::Error<UpdateLLMObsDatasetError>,
    > {
        match self
            .update_llm_obs_dataset_with_http_info(project_id, dataset_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Partially update an existing Agent Observability dataset within the specified project.
    pub async fn update_llm_obs_dataset_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetResponse>,
        datadog::Error<UpdateLLMObsDatasetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_dataset";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsDatasetResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsDatasetError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update one or more existing records in an Agent Observability dataset.
    pub async fn update_llm_obs_dataset_records(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRecordsUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse,
        datadog::Error<UpdateLLMObsDatasetRecordsError>,
    > {
        match self
            .update_llm_obs_dataset_records_with_http_info(project_id, dataset_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Update one or more existing records in an Agent Observability dataset.
    pub async fn update_llm_obs_dataset_records_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        body: crate::datadogV2::model::LLMObsDatasetRecordsUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse>,
        datadog::Error<UpdateLLMObsDatasetRecordsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_dataset_records";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/{project_id}/datasets/{dataset_id}/records",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::LLMObsDatasetRecordsMutationResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsDatasetRecordsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Partially update an existing Agent Observability experiment.
    pub async fn update_llm_obs_experiment(
        &self,
        experiment_id: String,
        body: crate::datadogV2::model::LLMObsExperimentUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsExperimentResponse,
        datadog::Error<UpdateLLMObsExperimentError>,
    > {
        match self
            .update_llm_obs_experiment_with_http_info(experiment_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Partially update an existing Agent Observability experiment.
    pub async fn update_llm_obs_experiment_with_http_info(
        &self,
        experiment_id: String,
        body: crate::datadogV2::model::LLMObsExperimentUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsExperimentResponse>,
        datadog::Error<UpdateLLMObsExperimentError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_experiment";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/experiments/{experiment_id}",
            local_configuration.get_operation_host(local_operation_id),
            experiment_id = datadog::urlencode(experiment_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsExperimentResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsExperimentError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Partially update an existing Agent Observability project.
    pub async fn update_llm_obs_project(
        &self,
        project_id: String,
        body: crate::datadogV2::model::LLMObsProjectUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsProjectResponse,
        datadog::Error<UpdateLLMObsProjectError>,
    > {
        match self
            .update_llm_obs_project_with_http_info(project_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Partially update an existing Agent Observability project.
    pub async fn update_llm_obs_project_with_http_info(
        &self,
        project_id: String,
        body: crate::datadogV2::model::LLMObsProjectUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsProjectResponse>,
        datadog::Error<UpdateLLMObsProjectError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_project";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/projects/{project_id}",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsProjectResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsProjectError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update the title, the description, or both, for an Agent Observability prompt.
    pub async fn update_llm_obs_prompt(
        &self,
        prompt_id: String,
        body: crate::datadogV2::model::LLMObsUpdatePromptRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsPromptResponse,
        datadog::Error<UpdateLLMObsPromptError>,
    > {
        match self
            .update_llm_obs_prompt_with_http_info(prompt_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Update the title, the description, or both, for an Agent Observability prompt.
    pub async fn update_llm_obs_prompt_with_http_info(
        &self,
        prompt_id: String,
        body: crate::datadogV2::model::LLMObsUpdatePromptRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPromptResponse>,
        datadog::Error<UpdateLLMObsPromptError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_prompt";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts/{prompt_id}",
            local_configuration.get_operation_host(local_operation_id),
            prompt_id = datadog::urlencode(prompt_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPromptResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsPromptError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update the description, the feature-flag environments, or both, for a specific version of an Agent Observability prompt.
    pub async fn update_llm_obs_prompt_version(
        &self,
        prompt_id: String,
        version: i64,
        body: crate::datadogV2::model::LLMObsUpdatePromptVersionRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsPromptVersionResponse,
        datadog::Error<UpdateLLMObsPromptVersionError>,
    > {
        match self
            .update_llm_obs_prompt_version_with_http_info(prompt_id, version, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Update the description, the feature-flag environments, or both, for a specific version of an Agent Observability prompt.
    pub async fn update_llm_obs_prompt_version_with_http_info(
        &self,
        prompt_id: String,
        version: i64,
        body: crate::datadogV2::model::LLMObsUpdatePromptVersionRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPromptVersionResponse>,
        datadog::Error<UpdateLLMObsPromptVersionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_llm_obs_prompt_version";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/prompts/{prompt_id}/versions/{version}",
            local_configuration.get_operation_host(local_operation_id),
            prompt_id = datadog::urlencode(prompt_id),
            version = version
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPromptVersionResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateLLMObsPromptVersionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Upload records to a dataset from a file. The request is a `multipart/form-data` upload containing a single `file` part.
    /// Currently only CSV is supported. The CSV must include an `input` column. Optional columns are `id`, `expected_output`, `metadata`, and `tags`.
    ///
    /// The response is a Server-Sent Events stream (`text/event-stream`) emitting progress updates while records are processed. The stream emits the following named events:
    ///   - `progress`: incremental record counts written so far.
    ///   - `completed`: terminal event with a JSON body containing `records_created`.
    ///   - `error`: terminal event with a JSON body containing an error `message`.
    pub async fn upload_llm_obs_dataset_records_file(
        &self,
        project_id: String,
        dataset_id: String,
        params: UploadLLMObsDatasetRecordsFileOptionalParams,
    ) -> Result<(), datadog::Error<UploadLLMObsDatasetRecordsFileError>> {
        match self
            .upload_llm_obs_dataset_records_file_with_http_info(project_id, dataset_id, params)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Upload records to a dataset from a file. The request is a `multipart/form-data` upload containing a single `file` part.
    /// Currently only CSV is supported. The CSV must include an `input` column. Optional columns are `id`, `expected_output`, `metadata`, and `tags`.
    ///
    /// The response is a Server-Sent Events stream (`text/event-stream`) emitting progress updates while records are processed. The stream emits the following named events:
    ///   - `progress`: incremental record counts written so far.
    ///   - `completed`: terminal event with a JSON body containing `records_created`.
    ///   - `error`: terminal event with a JSON body containing an error `message`.
    pub async fn upload_llm_obs_dataset_records_file_with_http_info(
        &self,
        project_id: String,
        dataset_id: String,
        params: UploadLLMObsDatasetRecordsFileOptionalParams,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<UploadLLMObsDatasetRecordsFileError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.upload_llm_obs_dataset_records_file";

        // unbox and build optional parameters
        let file = params.file;
        let deduplicate = params.deduplicate;
        let overwrite = params.overwrite;
        let tags = params.tags;
        let include_user_data = params.include_user_data;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v2/{project_id}/datasets/{dataset_id}/records/upload",
            local_configuration.get_operation_host(local_operation_id),
            project_id = datadog::urlencode(project_id),
            dataset_id = datadog::urlencode(dataset_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        if let Some(ref local_query_param) = deduplicate {
            local_req_builder =
                local_req_builder.query(&[("deduplicate", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = overwrite {
            local_req_builder =
                local_req_builder.query(&[("overwrite", &local_query_param.to_string())]);
        };
        if let Some(ref local) = tags {
            for param in local {
                local_req_builder = local_req_builder.query(&[("tags", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = include_user_data {
            local_req_builder =
                local_req_builder.query(&[("include[user_data]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert(
            "Content-Type",
            HeaderValue::from_static("multipart/form-data"),
        );
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build form parameters
        if let Some(file) = file {
            let mut local_form = form_data_builder::FormData::new(Vec::new());
            let cursor = std::io::Cursor::new(file);
            if let Err(e) = local_form.write_file(
                "file",
                cursor,
                Some("file".as_ref()),
                "application/octet-stream",
            ) {
                return Err(crate::datadog::Error::Io(e));
            };
            headers.insert(
                "Content-Type",
                local_form.content_type_header().parse().unwrap(),
            );
            let form_result = local_form.finish();
            match form_result {
                Ok(form) => local_req_builder = local_req_builder.body(form),
                Err(e) => return Err(crate::datadog::Error::Io(e)),
            };
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<UploadLLMObsDatasetRecordsFileError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create or update annotations on interactions in a queue. Each annotation is matched
    /// by `interaction_id` and the requesting user's identity.
    /// Use the optional `annotator` field to name an external person or automated system that produced the labels
    /// without changing the authenticated creator, modifier, permissions, or per-user matching behavior.
    /// Results and errors in the response are linked to request items by `interaction_id`.
    /// Errors for individual items are returned in the `errors` field without blocking the rest of the batch.
    /// Requests where every item is denied by queue access rules return `403`.
    pub async fn upsert_llm_obs_annotations(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationsRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsAnnotationsResponse,
        datadog::Error<UpsertLLMObsAnnotationsError>,
    > {
        match self
            .upsert_llm_obs_annotations_with_http_info(queue_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create or update annotations on interactions in a queue. Each annotation is matched
    /// by `interaction_id` and the requesting user's identity.
    /// Use the optional `annotator` field to name an external person or automated system that produced the labels
    /// without changing the authenticated creator, modifier, permissions, or per-user matching behavior.
    /// Results and errors in the response are linked to request items by `interaction_id`.
    /// Errors for individual items are returned in the `errors` field without blocking the rest of the batch.
    /// Requests where every item is denied by queue access rules return `403`.
    pub async fn upsert_llm_obs_annotations_with_http_info(
        &self,
        queue_id: String,
        body: crate::datadogV2::model::LLMObsAnnotationsRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsAnnotationsResponse>,
        datadog::Error<UpsertLLMObsAnnotationsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.upsert_llm_obs_annotations";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/annotation-queues/{queue_id}/annotations",
            local_configuration.get_operation_host(local_operation_id),
            queue_id = datadog::urlencode(queue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsAnnotationsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpsertLLMObsAnnotationsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new patterns configuration, or update an existing one when a configuration ID is provided.
    pub async fn upsert_llm_obs_patterns_config(
        &self,
        body: crate::datadogV2::model::LLMObsPatternsConfigUpsertRequest,
    ) -> Result<
        crate::datadogV2::model::LLMObsPatternsConfigResponse,
        datadog::Error<UpsertLLMObsPatternsConfigError>,
    > {
        match self
            .upsert_llm_obs_patterns_config_with_http_info(body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Create a new patterns configuration, or update an existing one when a configuration ID is provided.
    pub async fn upsert_llm_obs_patterns_config_with_http_info(
        &self,
        body: crate::datadogV2::model::LLMObsPatternsConfigUpsertRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::LLMObsPatternsConfigResponse>,
        datadog::Error<UpsertLLMObsPatternsConfigError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.upsert_llm_obs_patterns_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/llm-obs/v1/topic-discovery-configs",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::LLMObsPatternsConfigResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpsertLLMObsPatternsConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }
}
