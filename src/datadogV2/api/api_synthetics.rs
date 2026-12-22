// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// GetSyntheticsBrowserTestResultOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::get_synthetics_browser_test_result`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetSyntheticsBrowserTestResultOptionalParams {
    /// The event ID used to look up the result in the event store.
    pub event_id: Option<String>,
    /// The exact result event timestamp in Unix milliseconds. Omit if unknown.
    pub timestamp: Option<i64>,
}

impl GetSyntheticsBrowserTestResultOptionalParams {
    /// The event ID used to look up the result in the event store.
    pub fn event_id(mut self, value: String) -> Self {
        self.event_id = Some(value);
        self
    }
    /// The exact result event timestamp in Unix milliseconds. Omit if unknown.
    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }
}

/// GetSyntheticsTestResultOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::get_synthetics_test_result`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetSyntheticsTestResultOptionalParams {
    /// The event ID used to look up the result in the event store.
    pub event_id: Option<String>,
    /// The exact result event timestamp in Unix milliseconds. Omit if unknown.
    pub timestamp: Option<i64>,
}

impl GetSyntheticsTestResultOptionalParams {
    /// The event ID used to look up the result in the event store.
    pub fn event_id(mut self, value: String) -> Self {
        self.event_id = Some(value);
        self
    }
    /// The exact result event timestamp in Unix milliseconds. Omit if unknown.
    pub fn timestamp(mut self, value: i64) -> Self {
        self.timestamp = Some(value);
        self
    }
}

/// GetSyntheticsTestVersionOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::get_synthetics_test_version`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetSyntheticsTestVersionOptionalParams {
    /// If `true`, include change metadata in the response.
    pub include_change_metadata: Option<bool>,
    /// If `true`, only check whether the version exists without returning its full payload.
    /// Returns an empty object if the version exists, or 404 if not.
    pub only_check_existence: Option<bool>,
}

impl GetSyntheticsTestVersionOptionalParams {
    /// If `true`, include change metadata in the response.
    pub fn include_change_metadata(mut self, value: bool) -> Self {
        self.include_change_metadata = Some(value);
        self
    }
    /// If `true`, only check whether the version exists without returning its full payload.
    /// Returns an empty object if the version exists, or 404 if not.
    pub fn only_check_existence(mut self, value: bool) -> Self {
        self.only_check_existence = Some(value);
        self
    }
}

/// ListSyntheticsBrowserTestLatestResultsOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::list_synthetics_browser_test_latest_results`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSyntheticsBrowserTestLatestResultsOptionalParams {
    /// Timestamp in milliseconds from which to start querying results.
    pub from_ts: Option<i64>,
    /// Timestamp in milliseconds up to which to query results.
    pub to_ts: Option<i64>,
    /// Filter results by status.
    pub status: Option<crate::datadogV2::model::SyntheticsTestResultStatus>,
    /// Filter results by run type.
    pub run_type: Option<crate::datadogV2::model::SyntheticsTestResultRunType>,
    /// Locations for which to query results.
    pub probe_dc: Option<Vec<String>>,
    /// Device IDs for which to query results.
    pub device_id: Option<Vec<String>>,
}

impl ListSyntheticsBrowserTestLatestResultsOptionalParams {
    /// Timestamp in milliseconds from which to start querying results.
    pub fn from_ts(mut self, value: i64) -> Self {
        self.from_ts = Some(value);
        self
    }
    /// Timestamp in milliseconds up to which to query results.
    pub fn to_ts(mut self, value: i64) -> Self {
        self.to_ts = Some(value);
        self
    }
    /// Filter results by status.
    pub fn status(mut self, value: crate::datadogV2::model::SyntheticsTestResultStatus) -> Self {
        self.status = Some(value);
        self
    }
    /// Filter results by run type.
    pub fn run_type(mut self, value: crate::datadogV2::model::SyntheticsTestResultRunType) -> Self {
        self.run_type = Some(value);
        self
    }
    /// Locations for which to query results.
    pub fn probe_dc(mut self, value: Vec<String>) -> Self {
        self.probe_dc = Some(value);
        self
    }
    /// Device IDs for which to query results.
    pub fn device_id(mut self, value: Vec<String>) -> Self {
        self.device_id = Some(value);
        self
    }
}

/// ListSyntheticsDowntimesOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::list_synthetics_downtimes`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSyntheticsDowntimesOptionalParams {
    /// Comma-separated list of Synthetics test public IDs to filter downtimes by.
    pub filter_test_ids: Option<String>,
    /// If set to `true`, return only downtimes that are currently active.
    pub filter_active: Option<String>,
}

impl ListSyntheticsDowntimesOptionalParams {
    /// Comma-separated list of Synthetics test public IDs to filter downtimes by.
    pub fn filter_test_ids(mut self, value: String) -> Self {
        self.filter_test_ids = Some(value);
        self
    }
    /// If set to `true`, return only downtimes that are currently active.
    pub fn filter_active(mut self, value: String) -> Self {
        self.filter_active = Some(value);
        self
    }
}

/// ListSyntheticsTestLatestResultsOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::list_synthetics_test_latest_results`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSyntheticsTestLatestResultsOptionalParams {
    /// Timestamp in milliseconds from which to start querying results.
    pub from_ts: Option<i64>,
    /// Timestamp in milliseconds up to which to query results.
    pub to_ts: Option<i64>,
    /// Filter results by status.
    pub status: Option<crate::datadogV2::model::SyntheticsTestResultStatus>,
    /// Filter results by run type.
    pub run_type: Option<crate::datadogV2::model::SyntheticsTestResultRunType>,
    /// Locations for which to query results.
    pub probe_dc: Option<Vec<String>>,
    /// Device IDs for which to query results.
    pub device_id: Option<Vec<String>>,
}

impl ListSyntheticsTestLatestResultsOptionalParams {
    /// Timestamp in milliseconds from which to start querying results.
    pub fn from_ts(mut self, value: i64) -> Self {
        self.from_ts = Some(value);
        self
    }
    /// Timestamp in milliseconds up to which to query results.
    pub fn to_ts(mut self, value: i64) -> Self {
        self.to_ts = Some(value);
        self
    }
    /// Filter results by status.
    pub fn status(mut self, value: crate::datadogV2::model::SyntheticsTestResultStatus) -> Self {
        self.status = Some(value);
        self
    }
    /// Filter results by run type.
    pub fn run_type(mut self, value: crate::datadogV2::model::SyntheticsTestResultRunType) -> Self {
        self.run_type = Some(value);
        self
    }
    /// Locations for which to query results.
    pub fn probe_dc(mut self, value: Vec<String>) -> Self {
        self.probe_dc = Some(value);
        self
    }
    /// Device IDs for which to query results.
    pub fn device_id(mut self, value: Vec<String>) -> Self {
        self.device_id = Some(value);
        self
    }
}

/// ListSyntheticsTestVersionsOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::list_synthetics_test_versions`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSyntheticsTestVersionsOptionalParams {
    /// The version number of the last item from the previous page. Omit to get the first page.
    pub last_version_number: Option<i64>,
    /// Maximum number of version records to return per page.
    pub limit: Option<i64>,
}

impl ListSyntheticsTestVersionsOptionalParams {
    /// The version number of the last item from the previous page. Omit to get the first page.
    pub fn last_version_number(mut self, value: i64) -> Self {
        self.last_version_number = Some(value);
        self
    }
    /// Maximum number of version records to return per page.
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

/// SearchSuitesOptionalParams is a struct for passing parameters to the method [`SyntheticsAPI::search_suites`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct SearchSuitesOptionalParams {
    /// The search query.
    pub query: Option<String>,
    /// The sort order for the results (e.g., `name,asc` or `name,desc`).
    pub sort: Option<String>,
    /// If true, return only facets instead of full test details.
    pub facets_only: Option<bool>,
    /// The offset from which to start returning results.
    pub start: Option<i64>,
    /// The maximum number of results to return.
    pub count: Option<i64>,
}

impl SearchSuitesOptionalParams {
    /// The search query.
    pub fn query(mut self, value: String) -> Self {
        self.query = Some(value);
        self
    }
    /// The sort order for the results (e.g., `name,asc` or `name,desc`).
    pub fn sort(mut self, value: String) -> Self {
        self.sort = Some(value);
        self
    }
    /// If true, return only facets instead of full test details.
    pub fn facets_only(mut self, value: bool) -> Self {
        self.facets_only = Some(value);
        self
    }
    /// The offset from which to start returning results.
    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);
        self
    }
    /// The maximum number of results to return.
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }
}

/// AbortTestFileMultipartUploadError is a struct for typed errors of method [`SyntheticsAPI::abort_test_file_multipart_upload`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AbortTestFileMultipartUploadError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// AddTestToSyntheticsDowntimeError is a struct for typed errors of method [`SyntheticsAPI::add_test_to_synthetics_downtime`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AddTestToSyntheticsDowntimeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CompleteTestFileMultipartUploadError is a struct for typed errors of method [`SyntheticsAPI::complete_test_file_multipart_upload`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CompleteTestFileMultipartUploadError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateSyntheticsDowntimeError is a struct for typed errors of method [`SyntheticsAPI::create_synthetics_downtime`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSyntheticsDowntimeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateSyntheticsNetworkTestError is a struct for typed errors of method [`SyntheticsAPI::create_synthetics_network_test`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSyntheticsNetworkTestError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateSyntheticsSuiteError is a struct for typed errors of method [`SyntheticsAPI::create_synthetics_suite`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSyntheticsSuiteError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSyntheticsDowntimeError is a struct for typed errors of method [`SyntheticsAPI::delete_synthetics_downtime`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSyntheticsDowntimeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSyntheticsSuitesError is a struct for typed errors of method [`SyntheticsAPI::delete_synthetics_suites`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSyntheticsSuitesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSyntheticsTestsError is a struct for typed errors of method [`SyntheticsAPI::delete_synthetics_tests`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSyntheticsTestsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// EditSyntheticsSuiteError is a struct for typed errors of method [`SyntheticsAPI::edit_synthetics_suite`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EditSyntheticsSuiteError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetApiMultistepSubtestParentsError is a struct for typed errors of method [`SyntheticsAPI::get_api_multistep_subtest_parents`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetApiMultistepSubtestParentsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetApiMultistepSubtestsError is a struct for typed errors of method [`SyntheticsAPI::get_api_multistep_subtests`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetApiMultistepSubtestsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetOnDemandConcurrencyCapError is a struct for typed errors of method [`SyntheticsAPI::get_on_demand_concurrency_cap`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetOnDemandConcurrencyCapError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSyntheticsBrowserTestResultError is a struct for typed errors of method [`SyntheticsAPI::get_synthetics_browser_test_result`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSyntheticsBrowserTestResultError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSyntheticsDowntimeError is a struct for typed errors of method [`SyntheticsAPI::get_synthetics_downtime`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSyntheticsDowntimeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSyntheticsFastTestResultError is a struct for typed errors of method [`SyntheticsAPI::get_synthetics_fast_test_result`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSyntheticsFastTestResultError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSyntheticsNetworkTestError is a struct for typed errors of method [`SyntheticsAPI::get_synthetics_network_test`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSyntheticsNetworkTestError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSyntheticsSuiteError is a struct for typed errors of method [`SyntheticsAPI::get_synthetics_suite`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSyntheticsSuiteError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSyntheticsTestResultError is a struct for typed errors of method [`SyntheticsAPI::get_synthetics_test_result`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSyntheticsTestResultError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSyntheticsTestVersionError is a struct for typed errors of method [`SyntheticsAPI::get_synthetics_test_version`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSyntheticsTestVersionError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetTestFileDownloadUrlError is a struct for typed errors of method [`SyntheticsAPI::get_test_file_download_url`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetTestFileDownloadUrlError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetTestFileMultipartPresignedUrlsError is a struct for typed errors of method [`SyntheticsAPI::get_test_file_multipart_presigned_urls`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetTestFileMultipartPresignedUrlsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetTestParentSuitesError is a struct for typed errors of method [`SyntheticsAPI::get_test_parent_suites`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetTestParentSuitesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSyntheticsBrowserTestLatestResultsError is a struct for typed errors of method [`SyntheticsAPI::list_synthetics_browser_test_latest_results`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSyntheticsBrowserTestLatestResultsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSyntheticsDowntimesError is a struct for typed errors of method [`SyntheticsAPI::list_synthetics_downtimes`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSyntheticsDowntimesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSyntheticsTestLatestResultsError is a struct for typed errors of method [`SyntheticsAPI::list_synthetics_test_latest_results`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSyntheticsTestLatestResultsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSyntheticsTestVersionsError is a struct for typed errors of method [`SyntheticsAPI::list_synthetics_test_versions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSyntheticsTestVersionsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// PatchGlobalVariableError is a struct for typed errors of method [`SyntheticsAPI::patch_global_variable`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PatchGlobalVariableError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// PatchTestSuiteError is a struct for typed errors of method [`SyntheticsAPI::patch_test_suite`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PatchTestSuiteError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// PollSyntheticsTestResultsError is a struct for typed errors of method [`SyntheticsAPI::poll_synthetics_test_results`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PollSyntheticsTestResultsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// RemoveTestFromSyntheticsDowntimeError is a struct for typed errors of method [`SyntheticsAPI::remove_test_from_synthetics_downtime`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RemoveTestFromSyntheticsDowntimeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SearchSuitesError is a struct for typed errors of method [`SyntheticsAPI::search_suites`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchSuitesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SetOnDemandConcurrencyCapError is a struct for typed errors of method [`SyntheticsAPI::set_on_demand_concurrency_cap`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SetOnDemandConcurrencyCapError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSyntheticsDowntimeError is a struct for typed errors of method [`SyntheticsAPI::update_synthetics_downtime`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSyntheticsDowntimeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSyntheticsNetworkTestError is a struct for typed errors of method [`SyntheticsAPI::update_synthetics_network_test`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSyntheticsNetworkTestError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Synthetic tests use simulated requests and actions so you can monitor the availability and performance of systems and applications. Datadog supports the following types of synthetic tests:
/// - [API tests](<https://docs.datadoghq.com/synthetics/api_tests/>)
/// - [Browser tests](<https://docs.datadoghq.com/synthetics/browser_tests>)
/// - [Network Path tests](<https://docs.datadoghq.com/synthetics/network_path_tests/>)
/// - [Mobile Application tests](<https://docs.datadoghq.com/synthetics/mobile_app_testing>)
/// You can use the Datadog API to create, manage, and organize tests and test suites programmatically.
/// For more information, see the [Synthetic Monitoring documentation](<https://docs.datadoghq.com/synthetics/>).
#[derive(Debug, Clone)]
pub struct SyntheticsAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for SyntheticsAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl SyntheticsAPI {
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

    /// Abort an in-progress multipart file upload for a Synthetic test. This cancels the upload
    /// and releases any storage used by already-uploaded parts.
    pub async fn abort_test_file_multipart_upload(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileAbortMultipartUploadRequest,
    ) -> Result<(), datadog::Error<AbortTestFileMultipartUploadError>> {
        match self
            .abort_test_file_multipart_upload_with_http_info(public_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Abort an in-progress multipart file upload for a Synthetic test. This cancels the upload
    /// and releases any storage used by already-uploaded parts.
    pub async fn abort_test_file_multipart_upload_with_http_info(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileAbortMultipartUploadRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<AbortTestFileMultipartUploadError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.abort_test_file_multipart_upload";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/files/multipart-upload-abort",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            let local_entity: Option<AbortTestFileMultipartUploadError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Associate a Synthetics test with a downtime.
    pub async fn add_test_to_synthetics_downtime(
        &self,
        downtime_id: String,
        test_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsDowntimeResponse,
        datadog::Error<AddTestToSyntheticsDowntimeError>,
    > {
        match self
            .add_test_to_synthetics_downtime_with_http_info(downtime_id, test_id)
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

    /// Associate a Synthetics test with a downtime.
    pub async fn add_test_to_synthetics_downtime_with_http_info(
        &self,
        downtime_id: String,
        test_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsDowntimeResponse>,
        datadog::Error<AddTestToSyntheticsDowntimeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.add_test_to_synthetics_downtime";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/downtimes/{downtime_id}/tests/{test_id}",
            local_configuration.get_operation_host(local_operation_id),
            downtime_id = datadog::urlencode(downtime_id),
            test_id = datadog::urlencode(test_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsDowntimeResponse>(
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
            let local_entity: Option<AddTestToSyntheticsDowntimeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Complete a multipart file upload for a Synthetic test. Call this endpoint after all parts
    /// have been uploaded using the presigned URLs obtained from the multipart presigned URLs endpoint.
    pub async fn complete_test_file_multipart_upload(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileCompleteMultipartUploadRequest,
    ) -> Result<(), datadog::Error<CompleteTestFileMultipartUploadError>> {
        match self
            .complete_test_file_multipart_upload_with_http_info(public_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Complete a multipart file upload for a Synthetic test. Call this endpoint after all parts
    /// have been uploaded using the presigned URLs obtained from the multipart presigned URLs endpoint.
    pub async fn complete_test_file_multipart_upload_with_http_info(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileCompleteMultipartUploadRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<CompleteTestFileMultipartUploadError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.complete_test_file_multipart_upload";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/files/multipart-upload-complete",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            let local_entity: Option<CompleteTestFileMultipartUploadError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new Synthetics downtime.
    pub async fn create_synthetics_downtime(
        &self,
        body: crate::datadogV2::model::SyntheticsDowntimeRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsDowntimeResponse,
        datadog::Error<CreateSyntheticsDowntimeError>,
    > {
        match self.create_synthetics_downtime_with_http_info(body).await {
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

    /// Create a new Synthetics downtime.
    pub async fn create_synthetics_downtime_with_http_info(
        &self,
        body: crate::datadogV2::model::SyntheticsDowntimeRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsDowntimeResponse>,
        datadog::Error<CreateSyntheticsDowntimeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_synthetics_downtime";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/downtimes",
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsDowntimeResponse>(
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
            let local_entity: Option<CreateSyntheticsDowntimeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn create_synthetics_network_test(
        &self,
        body: crate::datadogV2::model::SyntheticsNetworkTestEditRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsNetworkTestResponse,
        datadog::Error<CreateSyntheticsNetworkTestError>,
    > {
        match self
            .create_synthetics_network_test_with_http_info(body)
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

    pub async fn create_synthetics_network_test_with_http_info(
        &self,
        body: crate::datadogV2::model::SyntheticsNetworkTestEditRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsNetworkTestResponse>,
        datadog::Error<CreateSyntheticsNetworkTestError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_synthetics_network_test";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/network",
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsNetworkTestResponse>(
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
            let local_entity: Option<CreateSyntheticsNetworkTestError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn create_synthetics_suite(
        &self,
        body: crate::datadogV2::model::SuiteCreateEditRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsSuiteResponse,
        datadog::Error<CreateSyntheticsSuiteError>,
    > {
        match self.create_synthetics_suite_with_http_info(body).await {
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

    pub async fn create_synthetics_suite_with_http_info(
        &self,
        body: crate::datadogV2::model::SuiteCreateEditRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsSuiteResponse>,
        datadog::Error<CreateSyntheticsSuiteError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_synthetics_suite";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/suites",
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsSuiteResponse>(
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
            let local_entity: Option<CreateSyntheticsSuiteError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a Synthetics downtime by its ID.
    pub async fn delete_synthetics_downtime(
        &self,
        downtime_id: String,
    ) -> Result<(), datadog::Error<DeleteSyntheticsDowntimeError>> {
        match self
            .delete_synthetics_downtime_with_http_info(downtime_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a Synthetics downtime by its ID.
    pub async fn delete_synthetics_downtime_with_http_info(
        &self,
        downtime_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteSyntheticsDowntimeError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_synthetics_downtime";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/downtimes/{downtime_id}",
            local_configuration.get_operation_host(local_operation_id),
            downtime_id = datadog::urlencode(downtime_id)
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
            let local_entity: Option<DeleteSyntheticsDowntimeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn delete_synthetics_suites(
        &self,
        body: crate::datadogV2::model::DeletedSuitesRequestDeleteRequest,
    ) -> Result<
        crate::datadogV2::model::DeletedSuitesResponse,
        datadog::Error<DeleteSyntheticsSuitesError>,
    > {
        match self.delete_synthetics_suites_with_http_info(body).await {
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

    pub async fn delete_synthetics_suites_with_http_info(
        &self,
        body: crate::datadogV2::model::DeletedSuitesRequestDeleteRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeletedSuitesResponse>,
        datadog::Error<DeleteSyntheticsSuitesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_synthetics_suites";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/suites/bulk-delete",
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
            match serde_json::from_str::<crate::datadogV2::model::DeletedSuitesResponse>(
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
            let local_entity: Option<DeleteSyntheticsSuitesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn delete_synthetics_tests(
        &self,
        body: crate::datadogV2::model::DeletedTestsRequestDeleteRequest,
    ) -> Result<
        crate::datadogV2::model::DeletedTestsResponse,
        datadog::Error<DeleteSyntheticsTestsError>,
    > {
        match self.delete_synthetics_tests_with_http_info(body).await {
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

    pub async fn delete_synthetics_tests_with_http_info(
        &self,
        body: crate::datadogV2::model::DeletedTestsRequestDeleteRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeletedTestsResponse>,
        datadog::Error<DeleteSyntheticsTestsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_synthetics_tests";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/bulk-delete",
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
            match serde_json::from_str::<crate::datadogV2::model::DeletedTestsResponse>(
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
            let local_entity: Option<DeleteSyntheticsTestsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn edit_synthetics_suite(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SuiteCreateEditRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsSuiteResponse,
        datadog::Error<EditSyntheticsSuiteError>,
    > {
        match self
            .edit_synthetics_suite_with_http_info(public_id, body)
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

    pub async fn edit_synthetics_suite_with_http_info(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SuiteCreateEditRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsSuiteResponse>,
        datadog::Error<EditSyntheticsSuiteError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.edit_synthetics_suite";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/suites/{public_id}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsSuiteResponse>(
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
            let local_entity: Option<EditSyntheticsSuiteError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the list of API multistep tests that include a given subtest,
    /// along with their monitor status.
    pub async fn get_api_multistep_subtest_parents(
        &self,
        public_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsApiMultistepParentTestsResponse,
        datadog::Error<GetApiMultistepSubtestParentsError>,
    > {
        match self
            .get_api_multistep_subtest_parents_with_http_info(public_id)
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

    /// Get the list of API multistep tests that include a given subtest,
    /// along with their monitor status.
    pub async fn get_api_multistep_subtest_parents_with_http_info(
        &self,
        public_id: String,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SyntheticsApiMultistepParentTestsResponse,
        >,
        datadog::Error<GetApiMultistepSubtestParentsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_api_multistep_subtest_parents";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/api-multistep/subtests/{public_id}/parents",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
                crate::datadogV2::model::SyntheticsApiMultistepParentTestsResponse,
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
            let local_entity: Option<GetApiMultistepSubtestParentsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the list of API tests that can be added as subtests to a given API multistep test.
    /// The current test is excluded from the list since a test cannot be a subtest of itself.
    pub async fn get_api_multistep_subtests(
        &self,
        public_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsApiMultistepSubtestsResponse,
        datadog::Error<GetApiMultistepSubtestsError>,
    > {
        match self
            .get_api_multistep_subtests_with_http_info(public_id)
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

    /// Get the list of API tests that can be added as subtests to a given API multistep test.
    /// The current test is excluded from the list since a test cannot be a subtest of itself.
    pub async fn get_api_multistep_subtests_with_http_info(
        &self,
        public_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsApiMultistepSubtestsResponse>,
        datadog::Error<GetApiMultistepSubtestsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_api_multistep_subtests";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/api-multistep/subtests/{public_id}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
                crate::datadogV2::model::SyntheticsApiMultistepSubtestsResponse,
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
            let local_entity: Option<GetApiMultistepSubtestsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the on-demand concurrency cap.
    pub async fn get_on_demand_concurrency_cap(
        &self,
    ) -> Result<
        crate::datadogV2::model::OnDemandConcurrencyCapResponse,
        datadog::Error<GetOnDemandConcurrencyCapError>,
    > {
        match self.get_on_demand_concurrency_cap_with_http_info().await {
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

    /// Get the on-demand concurrency cap.
    pub async fn get_on_demand_concurrency_cap_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::OnDemandConcurrencyCapResponse>,
        datadog::Error<GetOnDemandConcurrencyCapError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_on_demand_concurrency_cap";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/settings/on_demand_concurrency_cap",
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
            match serde_json::from_str::<crate::datadogV2::model::OnDemandConcurrencyCapResponse>(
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
            let local_entity: Option<GetOnDemandConcurrencyCapError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the full result of a Synthetic browser test.
    /// For browser tests, `GetSyntheticsTestResult` returns the same result.
    pub async fn get_synthetics_browser_test_result(
        &self,
        public_id: String,
        result_id: String,
        params: GetSyntheticsBrowserTestResultOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestResultResponse,
        datadog::Error<GetSyntheticsBrowserTestResultError>,
    > {
        match self
            .get_synthetics_browser_test_result_with_http_info(public_id, result_id, params)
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

    /// Get the full result of a Synthetic browser test.
    /// For browser tests, `GetSyntheticsTestResult` returns the same result.
    pub async fn get_synthetics_browser_test_result_with_http_info(
        &self,
        public_id: String,
        result_id: String,
        params: GetSyntheticsBrowserTestResultOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestResultResponse>,
        datadog::Error<GetSyntheticsBrowserTestResultError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_synthetics_browser_test_result";

        // unbox and build optional parameters
        let event_id = params.event_id;
        let timestamp = params.timestamp;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/browser/{public_id}/results/{result_id}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id),
            result_id = datadog::urlencode(result_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = event_id {
            local_req_builder =
                local_req_builder.query(&[("event_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = timestamp {
            local_req_builder =
                local_req_builder.query(&[("timestamp", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsTestResultResponse>(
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
            let local_entity: Option<GetSyntheticsBrowserTestResultError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a Synthetics downtime by its ID.
    pub async fn get_synthetics_downtime(
        &self,
        downtime_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsDowntimeResponse,
        datadog::Error<GetSyntheticsDowntimeError>,
    > {
        match self
            .get_synthetics_downtime_with_http_info(downtime_id)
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

    /// Get a Synthetics downtime by its ID.
    pub async fn get_synthetics_downtime_with_http_info(
        &self,
        downtime_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsDowntimeResponse>,
        datadog::Error<GetSyntheticsDowntimeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_synthetics_downtime";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/downtimes/{downtime_id}",
            local_configuration.get_operation_host(local_operation_id),
            downtime_id = datadog::urlencode(downtime_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsDowntimeResponse>(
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
            let local_entity: Option<GetSyntheticsDowntimeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve a test editor preview result using the `fast_check_id` UUID
    /// returned when the preview starts. If no result is available by the end of
    /// the lookup, the response body is `null`. To run a saved Synthetic test by
    /// public ID, use the Trigger Synthetic tests endpoint.
    pub async fn get_synthetics_fast_test_result(
        &self,
        id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsFastTestResult,
        datadog::Error<GetSyntheticsFastTestResultError>,
    > {
        match self
            .get_synthetics_fast_test_result_with_http_info(id)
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

    /// Retrieve a test editor preview result using the `fast_check_id` UUID
    /// returned when the preview starts. If no result is available by the end of
    /// the lookup, the response body is `null`. To run a saved Synthetic test by
    /// public ID, use the Trigger Synthetic tests endpoint.
    pub async fn get_synthetics_fast_test_result_with_http_info(
        &self,
        id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsFastTestResult>,
        datadog::Error<GetSyntheticsFastTestResultError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_synthetics_fast_test_result";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/fast/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsFastTestResult>(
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
            let local_entity: Option<GetSyntheticsFastTestResultError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn get_synthetics_network_test(
        &self,
        public_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsNetworkTestResponse,
        datadog::Error<GetSyntheticsNetworkTestError>,
    > {
        match self
            .get_synthetics_network_test_with_http_info(public_id)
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

    pub async fn get_synthetics_network_test_with_http_info(
        &self,
        public_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsNetworkTestResponse>,
        datadog::Error<GetSyntheticsNetworkTestError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_synthetics_network_test";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/network/{public_id}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsNetworkTestResponse>(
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
            let local_entity: Option<GetSyntheticsNetworkTestError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn get_synthetics_suite(
        &self,
        public_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsSuiteResponse,
        datadog::Error<GetSyntheticsSuiteError>,
    > {
        match self.get_synthetics_suite_with_http_info(public_id).await {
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

    pub async fn get_synthetics_suite_with_http_info(
        &self,
        public_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsSuiteResponse>,
        datadog::Error<GetSyntheticsSuiteError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_synthetics_suite";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/suites/{public_id}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsSuiteResponse>(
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
            let local_entity: Option<GetSyntheticsSuiteError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the full result of a Synthetic test, including API and browser tests, by test public ID and result ID.
    /// Keep result IDs as strings. Leave the optional `timestamp` unset unless you know the exact result event time
    /// in Unix milliseconds.
    ///
    /// To inspect what ran, follow `data.relationships.test` to the test resource in `included`, when present.
    /// Its `attributes.config` and `attributes.options` reflect run overrides and may differ from the current test.
    /// `attributes.version` identifies the saved test version when available.
    pub async fn get_synthetics_test_result(
        &self,
        public_id: String,
        result_id: String,
        params: GetSyntheticsTestResultOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestResultResponse,
        datadog::Error<GetSyntheticsTestResultError>,
    > {
        match self
            .get_synthetics_test_result_with_http_info(public_id, result_id, params)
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

    /// Get the full result of a Synthetic test, including API and browser tests, by test public ID and result ID.
    /// Keep result IDs as strings. Leave the optional `timestamp` unset unless you know the exact result event time
    /// in Unix milliseconds.
    ///
    /// To inspect what ran, follow `data.relationships.test` to the test resource in `included`, when present.
    /// Its `attributes.config` and `attributes.options` reflect run overrides and may differ from the current test.
    /// `attributes.version` identifies the saved test version when available.
    pub async fn get_synthetics_test_result_with_http_info(
        &self,
        public_id: String,
        result_id: String,
        params: GetSyntheticsTestResultOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestResultResponse>,
        datadog::Error<GetSyntheticsTestResultError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_synthetics_test_result";

        // unbox and build optional parameters
        let event_id = params.event_id;
        let timestamp = params.timestamp;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/results/{result_id}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id),
            result_id = datadog::urlencode(result_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = event_id {
            local_req_builder =
                local_req_builder.query(&[("event_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = timestamp {
            local_req_builder =
                local_req_builder.query(&[("timestamp", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsTestResultResponse>(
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
            let local_entity: Option<GetSyntheticsTestResultError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a specific version of a Synthetic test by its version number.
    ///
    /// To compare saved configurations, fetch each version you want to compare.
    /// Use the version recorded on the run or the `version_number` returned by
    /// **Get version history of a test** (`ListSyntheticsTestVersions`) for the same `public_id`.
    /// If history does not identify the version you need, stop rather than guessing.
    /// If a known version returns `404`, its configuration may no longer be available.
    /// Do not retry the same lookup or substitute another version.
    ///
    /// If you only need current settings, use **Get a test configuration** (`GetTest`) instead.
    pub async fn get_synthetics_test_version(
        &self,
        public_id: String,
        version_number: i64,
        params: GetSyntheticsTestVersionOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestVersionResponse,
        datadog::Error<GetSyntheticsTestVersionError>,
    > {
        match self
            .get_synthetics_test_version_with_http_info(public_id, version_number, params)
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

    /// Get a specific version of a Synthetic test by its version number.
    ///
    /// To compare saved configurations, fetch each version you want to compare.
    /// Use the version recorded on the run or the `version_number` returned by
    /// **Get version history of a test** (`ListSyntheticsTestVersions`) for the same `public_id`.
    /// If history does not identify the version you need, stop rather than guessing.
    /// If a known version returns `404`, its configuration may no longer be available.
    /// Do not retry the same lookup or substitute another version.
    ///
    /// If you only need current settings, use **Get a test configuration** (`GetTest`) instead.
    pub async fn get_synthetics_test_version_with_http_info(
        &self,
        public_id: String,
        version_number: i64,
        params: GetSyntheticsTestVersionOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestVersionResponse>,
        datadog::Error<GetSyntheticsTestVersionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_synthetics_test_version";

        // unbox and build optional parameters
        let include_change_metadata = params.include_change_metadata;
        let only_check_existence = params.only_check_existence;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/version_history/{version_number}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id),
            version_number = version_number
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = include_change_metadata {
            local_req_builder = local_req_builder
                .query(&[("include_change_metadata", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = only_check_existence {
            local_req_builder = local_req_builder
                .query(&[("only_check_existence", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsTestVersionResponse>(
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
            let local_entity: Option<GetSyntheticsTestVersionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a temporary presigned URL to download a file uploaded to a Synthetic test,
    /// such as a file sent in an API test request.
    ///
    /// Copy the file's existing `bucketKey` unchanged from the test configuration.
    /// For API request files, use `config.request.files[].bucketKey` from
    /// [Get an API test](<https://docs.datadoghq.com/api/latest/synthetics/get-an-api-test/>).
    ///
    /// This endpoint does not retrieve screenshots, DOM snapshots, or other files produced during a run.
    /// Do not pass keys from a run result's `bucket_keys`.
    /// To inspect a run's results, use
    /// [Get a test result](<https://docs.datadoghq.com/api/latest/synthetics/get-a-test-result/>).
    pub async fn get_test_file_download_url(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileDownloadRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestFileDownloadResponse,
        datadog::Error<GetTestFileDownloadUrlError>,
    > {
        match self
            .get_test_file_download_url_with_http_info(public_id, body)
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

    /// Get a temporary presigned URL to download a file uploaded to a Synthetic test,
    /// such as a file sent in an API test request.
    ///
    /// Copy the file's existing `bucketKey` unchanged from the test configuration.
    /// For API request files, use `config.request.files[].bucketKey` from
    /// [Get an API test](<https://docs.datadoghq.com/api/latest/synthetics/get-an-api-test/>).
    ///
    /// This endpoint does not retrieve screenshots, DOM snapshots, or other files produced during a run.
    /// Do not pass keys from a run result's `bucket_keys`.
    /// To inspect a run's results, use
    /// [Get a test result](<https://docs.datadoghq.com/api/latest/synthetics/get-a-test-result/>).
    pub async fn get_test_file_download_url_with_http_info(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileDownloadRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestFileDownloadResponse>,
        datadog::Error<GetTestFileDownloadUrlError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_test_file_download_url";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/files/download",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsTestFileDownloadResponse>(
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
            let local_entity: Option<GetTestFileDownloadUrlError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get presigned URLs for uploading a file to a Synthetic test using multipart upload.
    /// Returns the presigned URLs for each part along with the bucket key that references the file.
    pub async fn get_test_file_multipart_presigned_urls(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileMultipartPresignedUrlsRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestFileMultipartPresignedUrlsResponse,
        datadog::Error<GetTestFileMultipartPresignedUrlsError>,
    > {
        match self
            .get_test_file_multipart_presigned_urls_with_http_info(public_id, body)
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

    /// Get presigned URLs for uploading a file to a Synthetic test using multipart upload.
    /// Returns the presigned URLs for each part along with the bucket key that references the file.
    pub async fn get_test_file_multipart_presigned_urls_with_http_info(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsTestFileMultipartPresignedUrlsRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SyntheticsTestFileMultipartPresignedUrlsResponse,
        >,
        datadog::Error<GetTestFileMultipartPresignedUrlsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_test_file_multipart_presigned_urls";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/files/multipart-presigned-urls",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
                crate::datadogV2::model::SyntheticsTestFileMultipartPresignedUrlsResponse,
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
            let local_entity: Option<GetTestFileMultipartPresignedUrlsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the list of parent suites and their status for a given Synthetic test.
    pub async fn get_test_parent_suites(
        &self,
        public_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestParentSuitesResponse,
        datadog::Error<GetTestParentSuitesError>,
    > {
        match self.get_test_parent_suites_with_http_info(public_id).await {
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

    /// Get the list of parent suites and their status for a given Synthetic test.
    pub async fn get_test_parent_suites_with_http_info(
        &self,
        public_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestParentSuitesResponse>,
        datadog::Error<GetTestParentSuitesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_test_parent_suites";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/parent-suites",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsTestParentSuitesResponse>(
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
            let local_entity: Option<GetTestParentSuitesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the latest result summaries for a Synthetic browser test.
    /// For browser tests, `ListSyntheticsTestLatestResults` returns the same summaries.
    ///
    /// The response includes up to 150 of the most recent matching result summaries. If it contains 150 summaries,
    /// more runs may match even when you specify `from_ts` and `to_ts`. This endpoint doesn't support pagination.
    /// To retrieve all matching summaries, query smaller, non-overlapping time windows.
    ///
    /// To filter tests across your organization by monitor status, state, or tags, use
    /// the Search Synthetic tests with filters endpoint.
    pub async fn list_synthetics_browser_test_latest_results(
        &self,
        public_id: String,
        params: ListSyntheticsBrowserTestLatestResultsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestLatestResultsResponse,
        datadog::Error<ListSyntheticsBrowserTestLatestResultsError>,
    > {
        match self
            .list_synthetics_browser_test_latest_results_with_http_info(public_id, params)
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

    /// Get the latest result summaries for a Synthetic browser test.
    /// For browser tests, `ListSyntheticsTestLatestResults` returns the same summaries.
    ///
    /// The response includes up to 150 of the most recent matching result summaries. If it contains 150 summaries,
    /// more runs may match even when you specify `from_ts` and `to_ts`. This endpoint doesn't support pagination.
    /// To retrieve all matching summaries, query smaller, non-overlapping time windows.
    ///
    /// To filter tests across your organization by monitor status, state, or tags, use
    /// the Search Synthetic tests with filters endpoint.
    pub async fn list_synthetics_browser_test_latest_results_with_http_info(
        &self,
        public_id: String,
        params: ListSyntheticsBrowserTestLatestResultsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestLatestResultsResponse>,
        datadog::Error<ListSyntheticsBrowserTestLatestResultsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_synthetics_browser_test_latest_results";

        // unbox and build optional parameters
        let from_ts = params.from_ts;
        let to_ts = params.to_ts;
        let status = params.status;
        let run_type = params.run_type;
        let probe_dc = params.probe_dc;
        let device_id = params.device_id;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/browser/{public_id}/results",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = from_ts {
            local_req_builder =
                local_req_builder.query(&[("from_ts", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = to_ts {
            local_req_builder =
                local_req_builder.query(&[("to_ts", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = status {
            local_req_builder =
                local_req_builder.query(&[("status", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = run_type {
            local_req_builder =
                local_req_builder.query(&[("runType", &local_query_param.to_string())]);
        };
        if let Some(ref local) = probe_dc {
            for param in local {
                local_req_builder = local_req_builder.query(&[("probe_dc", &param.to_string())]);
            }
        };
        if let Some(ref local) = device_id {
            for param in local {
                local_req_builder = local_req_builder.query(&[("device_id", &param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsTestLatestResultsResponse>(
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
            let local_entity: Option<ListSyntheticsBrowserTestLatestResultsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a list of all Synthetics downtimes for your organization.
    pub async fn list_synthetics_downtimes(
        &self,
        params: ListSyntheticsDowntimesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsDowntimesResponse,
        datadog::Error<ListSyntheticsDowntimesError>,
    > {
        match self.list_synthetics_downtimes_with_http_info(params).await {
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

    /// Get a list of all Synthetics downtimes for your organization.
    pub async fn list_synthetics_downtimes_with_http_info(
        &self,
        params: ListSyntheticsDowntimesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsDowntimesResponse>,
        datadog::Error<ListSyntheticsDowntimesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_synthetics_downtimes";

        // unbox and build optional parameters
        let filter_test_ids = params.filter_test_ids;
        let filter_active = params.filter_active;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/downtimes",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_test_ids {
            local_req_builder =
                local_req_builder.query(&[("filter[test_ids]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_active {
            local_req_builder =
                local_req_builder.query(&[("filter[active]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsDowntimesResponse>(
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
            let local_entity: Option<ListSyntheticsDowntimesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the latest run summaries for a Synthetic test, including API and browser tests.
    /// To find the latest completed run, omit the `status` filter and use the completed result with the most
    /// recent `started_at`. Completed fast retries are included. To inspect a failed assertion, pass that
    /// result's `id` to the Get a test result endpoint.
    ///
    /// The response includes up to 150 of the most recent matching result summaries. If it contains 150 summaries,
    /// more runs may match even when you specify `from_ts` and `to_ts`. This endpoint doesn't support pagination.
    /// To retrieve all matching summaries, query smaller, non-overlapping time windows.
    /// The response can include a retry without its initial attempt, even when it returns fewer than 150 summaries.
    ///
    /// To find a failed run without a result ID, use `status=failed` with bounded `from_ts` and `to_ts` values
    /// in Unix milliseconds. For an unresolved alert, treat nearby failures as candidates only.
    /// Pass the selected summary's `id` as `result_id` to the Get a test result endpoint.
    /// To filter tests across your organization by monitor status, state, or tags, use
    /// the Search Synthetic tests with filters endpoint.
    pub async fn list_synthetics_test_latest_results(
        &self,
        public_id: String,
        params: ListSyntheticsTestLatestResultsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestLatestResultsResponse,
        datadog::Error<ListSyntheticsTestLatestResultsError>,
    > {
        match self
            .list_synthetics_test_latest_results_with_http_info(public_id, params)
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

    /// Get the latest run summaries for a Synthetic test, including API and browser tests.
    /// To find the latest completed run, omit the `status` filter and use the completed result with the most
    /// recent `started_at`. Completed fast retries are included. To inspect a failed assertion, pass that
    /// result's `id` to the Get a test result endpoint.
    ///
    /// The response includes up to 150 of the most recent matching result summaries. If it contains 150 summaries,
    /// more runs may match even when you specify `from_ts` and `to_ts`. This endpoint doesn't support pagination.
    /// To retrieve all matching summaries, query smaller, non-overlapping time windows.
    /// The response can include a retry without its initial attempt, even when it returns fewer than 150 summaries.
    ///
    /// To find a failed run without a result ID, use `status=failed` with bounded `from_ts` and `to_ts` values
    /// in Unix milliseconds. For an unresolved alert, treat nearby failures as candidates only.
    /// Pass the selected summary's `id` as `result_id` to the Get a test result endpoint.
    /// To filter tests across your organization by monitor status, state, or tags, use
    /// the Search Synthetic tests with filters endpoint.
    pub async fn list_synthetics_test_latest_results_with_http_info(
        &self,
        public_id: String,
        params: ListSyntheticsTestLatestResultsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestLatestResultsResponse>,
        datadog::Error<ListSyntheticsTestLatestResultsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_synthetics_test_latest_results";

        // unbox and build optional parameters
        let from_ts = params.from_ts;
        let to_ts = params.to_ts;
        let status = params.status;
        let run_type = params.run_type;
        let probe_dc = params.probe_dc;
        let device_id = params.device_id;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/results",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = from_ts {
            local_req_builder =
                local_req_builder.query(&[("from_ts", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = to_ts {
            local_req_builder =
                local_req_builder.query(&[("to_ts", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = status {
            local_req_builder =
                local_req_builder.query(&[("status", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = run_type {
            local_req_builder =
                local_req_builder.query(&[("runType", &local_query_param.to_string())]);
        };
        if let Some(ref local) = probe_dc {
            for param in local {
                local_req_builder = local_req_builder.query(&[("probe_dc", &param.to_string())]);
            }
        };
        if let Some(ref local) = device_id {
            for param in local {
                local_req_builder = local_req_builder.query(&[("device_id", &param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsTestLatestResultsResponse>(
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
            let local_entity: Option<ListSyntheticsTestLatestResultsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List retained configuration versions for a Synthetic test, newest first.
    /// Each item's `attributes` contains `version_number` and `version_payload_created_at`.
    /// To fetch a listed configuration, pass its `version_number` to
    /// **Get a specific version of a test** (`GetSyntheticsTestVersion`) for the same test.
    ///
    /// For older entries, pass `meta.next_last_version_number` as `last_version_number`.
    /// Stop paging when the response contains no entries or the cursor is absent or `null`.
    /// For the current configuration, use **Get a test configuration** (`GetTest`).
    pub async fn list_synthetics_test_versions(
        &self,
        public_id: String,
        params: ListSyntheticsTestVersionsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsTestVersionHistoryResponse,
        datadog::Error<ListSyntheticsTestVersionsError>,
    > {
        match self
            .list_synthetics_test_versions_with_http_info(public_id, params)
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

    /// List retained configuration versions for a Synthetic test, newest first.
    /// Each item's `attributes` contains `version_number` and `version_payload_created_at`.
    /// To fetch a listed configuration, pass its `version_number` to
    /// **Get a specific version of a test** (`GetSyntheticsTestVersion`) for the same test.
    ///
    /// For older entries, pass `meta.next_last_version_number` as `last_version_number`.
    /// Stop paging when the response contains no entries or the cursor is absent or `null`.
    /// For the current configuration, use **Get a test configuration** (`GetTest`).
    pub async fn list_synthetics_test_versions_with_http_info(
        &self,
        public_id: String,
        params: ListSyntheticsTestVersionsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsTestVersionHistoryResponse>,
        datadog::Error<ListSyntheticsTestVersionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_synthetics_test_versions";

        // unbox and build optional parameters
        let last_version_number = params.last_version_number;
        let limit = params.limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/{public_id}/version_history",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = last_version_number {
            local_req_builder =
                local_req_builder.query(&[("last_version_number", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SyntheticsTestVersionHistoryResponse,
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
            let local_entity: Option<ListSyntheticsTestVersionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Patch a global variable using JSON Patch (RFC 6902).
    /// This endpoint allows partial updates to a global variable by specifying only the fields to modify.
    ///
    /// Common operations include:
    /// - Replace field values: `{"op": "replace", "path": "/name", "value": "new_name"}`
    /// - Update nested values: `{"op": "replace", "path": "/value/value", "value": "new_value"}`
    /// - Add/update tags: `{"op": "add", "path": "/tags/-", "value": "new_tag"}`
    /// - Remove fields: `{"op": "remove", "path": "/description"}`
    pub async fn patch_global_variable(
        &self,
        variable_id: String,
        body: crate::datadogV2::model::GlobalVariableJsonPatchRequest,
    ) -> Result<
        crate::datadogV2::model::GlobalVariableResponse,
        datadog::Error<PatchGlobalVariableError>,
    > {
        match self
            .patch_global_variable_with_http_info(variable_id, body)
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

    /// Patch a global variable using JSON Patch (RFC 6902).
    /// This endpoint allows partial updates to a global variable by specifying only the fields to modify.
    ///
    /// Common operations include:
    /// - Replace field values: `{"op": "replace", "path": "/name", "value": "new_name"}`
    /// - Update nested values: `{"op": "replace", "path": "/value/value", "value": "new_value"}`
    /// - Add/update tags: `{"op": "add", "path": "/tags/-", "value": "new_tag"}`
    /// - Remove fields: `{"op": "remove", "path": "/description"}`
    pub async fn patch_global_variable_with_http_info(
        &self,
        variable_id: String,
        body: crate::datadogV2::model::GlobalVariableJsonPatchRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GlobalVariableResponse>,
        datadog::Error<PatchGlobalVariableError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.patch_global_variable";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/variables/{variable_id}/jsonpatch",
            local_configuration.get_operation_host(local_operation_id),
            variable_id = datadog::urlencode(variable_id)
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
            match serde_json::from_str::<crate::datadogV2::model::GlobalVariableResponse>(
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
            let local_entity: Option<PatchGlobalVariableError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Patch a Synthetic test suite using JSON Patch (RFC 6902).
    /// Use partial updates to modify only specific fields of a test suite.
    ///
    /// Common operations include:
    /// - Replace field values: `{"op": "replace", "path": "/name", "value": "new_name"}`
    /// - Add/update tags: `{"op": "add", "path": "/tags/-", "value": "new_tag"}`
    /// - Remove fields: `{"op": "remove", "path": "/message"}`
    pub async fn patch_test_suite(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SuiteJsonPatchRequest,
    ) -> Result<crate::datadogV2::model::SyntheticsSuiteResponse, datadog::Error<PatchTestSuiteError>>
    {
        match self.patch_test_suite_with_http_info(public_id, body).await {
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

    /// Patch a Synthetic test suite using JSON Patch (RFC 6902).
    /// Use partial updates to modify only specific fields of a test suite.
    ///
    /// Common operations include:
    /// - Replace field values: `{"op": "replace", "path": "/name", "value": "new_name"}`
    /// - Add/update tags: `{"op": "add", "path": "/tags/-", "value": "new_tag"}`
    /// - Remove fields: `{"op": "remove", "path": "/message"}`
    pub async fn patch_test_suite_with_http_info(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SuiteJsonPatchRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsSuiteResponse>,
        datadog::Error<PatchTestSuiteError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.patch_test_suite";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/suites/{public_id}/jsonpatch",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsSuiteResponse>(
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
            let local_entity: Option<PatchTestSuiteError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get results for runs started with the Trigger Synthetic tests or Trigger
    /// tests from CI/CD pipelines endpoints. Pass the returned run IDs in
    /// `result_ids` as a JSON-encoded array of strings.
    ///
    /// A pending run can appear in the response without `attributes.result.status`.
    /// Keep the finished results and poll the remaining run IDs until each has a
    /// final status or your deadline expires. If any requested run ID can't be
    /// found, the request can return `404`.
    pub async fn poll_synthetics_test_results(
        &self,
        result_ids: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsPollTestResultsResponse,
        datadog::Error<PollSyntheticsTestResultsError>,
    > {
        match self
            .poll_synthetics_test_results_with_http_info(result_ids)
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

    /// Get results for runs started with the Trigger Synthetic tests or Trigger
    /// tests from CI/CD pipelines endpoints. Pass the returned run IDs in
    /// `result_ids` as a JSON-encoded array of strings.
    ///
    /// A pending run can appear in the response without `attributes.result.status`.
    /// Keep the finished results and poll the remaining run IDs until each has a
    /// final status or your deadline expires. If any requested run ID can't be
    /// found, the request can return `404`.
    pub async fn poll_synthetics_test_results_with_http_info(
        &self,
        result_ids: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsPollTestResultsResponse>,
        datadog::Error<PollSyntheticsTestResultsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.poll_synthetics_test_results";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/poll_results",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("result_ids", &result_ids.to_string())]);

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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsPollTestResultsResponse>(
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
            let local_entity: Option<PollSyntheticsTestResultsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Disassociate a Synthetics test from a downtime.
    pub async fn remove_test_from_synthetics_downtime(
        &self,
        downtime_id: String,
        test_id: String,
    ) -> Result<
        crate::datadogV2::model::SyntheticsDowntimeResponse,
        datadog::Error<RemoveTestFromSyntheticsDowntimeError>,
    > {
        match self
            .remove_test_from_synthetics_downtime_with_http_info(downtime_id, test_id)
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

    /// Disassociate a Synthetics test from a downtime.
    pub async fn remove_test_from_synthetics_downtime_with_http_info(
        &self,
        downtime_id: String,
        test_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsDowntimeResponse>,
        datadog::Error<RemoveTestFromSyntheticsDowntimeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.remove_test_from_synthetics_downtime";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/downtimes/{downtime_id}/tests/{test_id}",
            local_configuration.get_operation_host(local_operation_id),
            downtime_id = datadog::urlencode(downtime_id),
            test_id = datadog::urlencode(test_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsDowntimeResponse>(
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
            let local_entity: Option<RemoveTestFromSyntheticsDowntimeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Search for test suites.
    pub async fn search_suites(
        &self,
        params: SearchSuitesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SyntheticsSuiteSearchResponse,
        datadog::Error<SearchSuitesError>,
    > {
        match self.search_suites_with_http_info(params).await {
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

    /// Search for test suites.
    pub async fn search_suites_with_http_info(
        &self,
        params: SearchSuitesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsSuiteSearchResponse>,
        datadog::Error<SearchSuitesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.search_suites";

        // unbox and build optional parameters
        let query = params.query;
        let sort = params.sort;
        let facets_only = params.facets_only;
        let start = params.start;
        let count = params.count;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/suites/search",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = query {
            local_req_builder =
                local_req_builder.query(&[("query", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = facets_only {
            local_req_builder =
                local_req_builder.query(&[("facets_only", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = start {
            local_req_builder =
                local_req_builder.query(&[("start", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = count {
            local_req_builder =
                local_req_builder.query(&[("count", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsSuiteSearchResponse>(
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
            let local_entity: Option<SearchSuitesError> = serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Save new value for on-demand concurrency cap.
    pub async fn set_on_demand_concurrency_cap(
        &self,
        body: crate::datadogV2::model::OnDemandConcurrencyCapAttributes,
    ) -> Result<
        crate::datadogV2::model::OnDemandConcurrencyCapResponse,
        datadog::Error<SetOnDemandConcurrencyCapError>,
    > {
        match self
            .set_on_demand_concurrency_cap_with_http_info(body)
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

    /// Save new value for on-demand concurrency cap.
    pub async fn set_on_demand_concurrency_cap_with_http_info(
        &self,
        body: crate::datadogV2::model::OnDemandConcurrencyCapAttributes,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::OnDemandConcurrencyCapResponse>,
        datadog::Error<SetOnDemandConcurrencyCapError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.set_on_demand_concurrency_cap";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/settings/on_demand_concurrency_cap",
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
            match serde_json::from_str::<crate::datadogV2::model::OnDemandConcurrencyCapResponse>(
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
            let local_entity: Option<SetOnDemandConcurrencyCapError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update a Synthetics downtime by its ID.
    pub async fn update_synthetics_downtime(
        &self,
        downtime_id: String,
        body: crate::datadogV2::model::SyntheticsDowntimeRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsDowntimeResponse,
        datadog::Error<UpdateSyntheticsDowntimeError>,
    > {
        match self
            .update_synthetics_downtime_with_http_info(downtime_id, body)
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

    /// Update a Synthetics downtime by its ID.
    pub async fn update_synthetics_downtime_with_http_info(
        &self,
        downtime_id: String,
        body: crate::datadogV2::model::SyntheticsDowntimeRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsDowntimeResponse>,
        datadog::Error<UpdateSyntheticsDowntimeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_synthetics_downtime";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/downtimes/{downtime_id}",
            local_configuration.get_operation_host(local_operation_id),
            downtime_id = datadog::urlencode(downtime_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsDowntimeResponse>(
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
            let local_entity: Option<UpdateSyntheticsDowntimeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    pub async fn update_synthetics_network_test(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsNetworkTestEditRequest,
    ) -> Result<
        crate::datadogV2::model::SyntheticsNetworkTestResponse,
        datadog::Error<UpdateSyntheticsNetworkTestError>,
    > {
        match self
            .update_synthetics_network_test_with_http_info(public_id, body)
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

    pub async fn update_synthetics_network_test_with_http_info(
        &self,
        public_id: String,
        body: crate::datadogV2::model::SyntheticsNetworkTestEditRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SyntheticsNetworkTestResponse>,
        datadog::Error<UpdateSyntheticsNetworkTestError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_synthetics_network_test";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/synthetics/tests/network/{public_id}",
            local_configuration.get_operation_host(local_operation_id),
            public_id = datadog::urlencode(public_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SyntheticsNetworkTestResponse>(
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
            let local_entity: Option<UpdateSyntheticsNetworkTestError> =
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
