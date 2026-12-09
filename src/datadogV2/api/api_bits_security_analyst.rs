// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// CountSecurityAgentInvestigationsOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::count_security_agent_investigations`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct CountSecurityAgentInvestigationsOptionalParams {
    /// Only investigations whose signal title contains this text, case-insensitive.
    pub filter_title: Option<String>,
    /// Only investigations last updated at or after this time, as RFC 3339 or milliseconds since the epoch.
    pub filter_from: Option<String>,
    /// Only investigations last updated at or before this time, as RFC 3339 or milliseconds since the epoch.
    pub filter_to: Option<String>,
    /// Only investigations with one of these verdicts: `benign`, `suspicious`, or `malicious`.
    /// Comma-separated values; an investigation matches any of them.
    pub filter_verdict: Option<String>,
    /// Only investigations of signals from one of these detection rule IDs. Comma-separated values; an
    /// investigation matches any of them.
    pub filter_rule_id: Option<String>,
    /// Only investigations of signals from detection rules of one of these types, as returned by the count with
    /// `field=rule_type`. Comma-separated values; an investigation matches any of them.
    pub filter_rule_type: Option<String>,
    /// Only investigations of signals with one of these severities: `info`, `low`, `medium`, `high`, or `critical`.
    /// Comma-separated values; an investigation matches any of them.
    pub filter_signal_severity: Option<String>,
    /// Only investigations of signals from one of these sources, as returned by the count with
    /// `field=signal_source`. Comma-separated values; an investigation matches any of them.
    pub filter_signal_source: Option<String>,
    /// Only investigations whose signal has all of these tags, written `key:value`. Comma-separated values; an
    /// investigation must have every one of them.
    pub filter_tags: Option<String>,
    /// Only investigations whose signal has all of these entities. Write each entity as `attribute:value`, matching the
    /// values returned by the count endpoint with `field=entity`. Comma-separated values; an investigation must have
    /// every one of them.
    pub filter_entity: Option<String>,
}

impl CountSecurityAgentInvestigationsOptionalParams {
    /// Only investigations whose signal title contains this text, case-insensitive.
    pub fn filter_title(mut self, value: String) -> Self {
        self.filter_title = Some(value);
        self
    }
    /// Only investigations last updated at or after this time, as RFC 3339 or milliseconds since the epoch.
    pub fn filter_from(mut self, value: String) -> Self {
        self.filter_from = Some(value);
        self
    }
    /// Only investigations last updated at or before this time, as RFC 3339 or milliseconds since the epoch.
    pub fn filter_to(mut self, value: String) -> Self {
        self.filter_to = Some(value);
        self
    }
    /// Only investigations with one of these verdicts: `benign`, `suspicious`, or `malicious`.
    /// Comma-separated values; an investigation matches any of them.
    pub fn filter_verdict(mut self, value: String) -> Self {
        self.filter_verdict = Some(value);
        self
    }
    /// Only investigations of signals from one of these detection rule IDs. Comma-separated values; an
    /// investigation matches any of them.
    pub fn filter_rule_id(mut self, value: String) -> Self {
        self.filter_rule_id = Some(value);
        self
    }
    /// Only investigations of signals from detection rules of one of these types, as returned by the count with
    /// `field=rule_type`. Comma-separated values; an investigation matches any of them.
    pub fn filter_rule_type(mut self, value: String) -> Self {
        self.filter_rule_type = Some(value);
        self
    }
    /// Only investigations of signals with one of these severities: `info`, `low`, `medium`, `high`, or `critical`.
    /// Comma-separated values; an investigation matches any of them.
    pub fn filter_signal_severity(mut self, value: String) -> Self {
        self.filter_signal_severity = Some(value);
        self
    }
    /// Only investigations of signals from one of these sources, as returned by the count with
    /// `field=signal_source`. Comma-separated values; an investigation matches any of them.
    pub fn filter_signal_source(mut self, value: String) -> Self {
        self.filter_signal_source = Some(value);
        self
    }
    /// Only investigations whose signal has all of these tags, written `key:value`. Comma-separated values; an
    /// investigation must have every one of them.
    pub fn filter_tags(mut self, value: String) -> Self {
        self.filter_tags = Some(value);
        self
    }
    /// Only investigations whose signal has all of these entities. Write each entity as `attribute:value`, matching the
    /// values returned by the count endpoint with `field=entity`. Comma-separated values; an investigation must have
    /// every one of them.
    pub fn filter_entity(mut self, value: String) -> Self {
        self.filter_entity = Some(value);
        self
    }
}

/// GetSecurityAgentInvestigationOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::get_security_agent_investigation`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetSecurityAgentInvestigationOptionalParams {
    /// Attributes to return, comma-separated. Defaults to all attributes.
    pub fields_investigations:
        Option<Vec<crate::datadogV2::model::SecurityAgentInvestigationField>>,
}

impl GetSecurityAgentInvestigationOptionalParams {
    /// Attributes to return, comma-separated. Defaults to all attributes.
    pub fn fields_investigations(
        mut self,
        value: Vec<crate::datadogV2::model::SecurityAgentInvestigationField>,
    ) -> Self {
        self.fields_investigations = Some(value);
        self
    }
}

/// ListSecurityAgentGlobalKnowledgeVersionsOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::list_security_agent_global_knowledge_versions`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityAgentGlobalKnowledgeVersionsOptionalParams {
    /// Zero-indexed page number.
    pub page_number: Option<i64>,
    /// Number of versions to return per page (between 1 and 50).
    pub page_size: Option<i64>,
}

impl ListSecurityAgentGlobalKnowledgeVersionsOptionalParams {
    /// Zero-indexed page number.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of versions to return per page (between 1 and 50).
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// ListSecurityAgentGuidanceOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::list_security_agent_guidance`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityAgentGuidanceOptionalParams {
    /// Filter guidance entries by status (`enabled` or `disabled`).
    pub filter_status: Option<String>,
    /// Filter guidance entries scoped to the specified signal tag (`key:value` or `key:*`).
    pub filter_tag: Option<String>,
    /// Search query matched against guidance name and content (maximum 256 bytes).
    pub filter_query: Option<String>,
    /// Zero-indexed page number.
    pub page_number: Option<i64>,
    /// Number of guidance entries per page (between 1 and 50).
    pub page_size: Option<i64>,
}

impl ListSecurityAgentGuidanceOptionalParams {
    /// Filter guidance entries by status (`enabled` or `disabled`).
    pub fn filter_status(mut self, value: String) -> Self {
        self.filter_status = Some(value);
        self
    }
    /// Filter guidance entries scoped to the specified signal tag (`key:value` or `key:*`).
    pub fn filter_tag(mut self, value: String) -> Self {
        self.filter_tag = Some(value);
        self
    }
    /// Search query matched against guidance name and content (maximum 256 bytes).
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Zero-indexed page number.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of guidance entries per page (between 1 and 50).
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// ListSecurityAgentGuidanceVersionsOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::list_security_agent_guidance_versions`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityAgentGuidanceVersionsOptionalParams {
    /// Zero-indexed page number.
    pub page_number: Option<i64>,
    /// Number of versions per page (between 1 and 50).
    pub page_size: Option<i64>,
}

impl ListSecurityAgentGuidanceVersionsOptionalParams {
    /// Zero-indexed page number.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of versions per page (between 1 and 50).
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// ListSecurityAgentInvestigationsOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::list_security_agent_investigations`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityAgentInvestigationsOptionalParams {
    /// List every investigation of this signal, newest first. Accepts the signal ID in its V1 form, which starts
    /// with `AQ`, or in its longer V3 form, which starts with `Aw`. Investigations carry the V1 form, so their
    /// `signal_id` can differ from the ID you pass. Can't be combined with other filters or with `sort`.
    pub filter_signal_id: Option<String>,
    /// Only investigations whose signal title contains this text, case-insensitive.
    pub filter_title: Option<String>,
    /// Only investigations last updated at or after this time, as RFC 3339 or milliseconds since the epoch.
    pub filter_from: Option<String>,
    /// Only investigations last updated at or before this time, as RFC 3339 or milliseconds since the epoch.
    pub filter_to: Option<String>,
    /// Only investigations with one of these verdicts: `benign`, `suspicious`, or `malicious`.
    /// Comma-separated values; an investigation matches any of them.
    pub filter_verdict: Option<String>,
    /// Only investigations in one of these states: `investigating` or `completed`. Investigations reported as
    /// `failed` match `investigating`. Comma-separated values; an investigation matches any of them.
    pub filter_state: Option<String>,
    /// Only investigations of signals from one of these detection rule IDs. Comma-separated values; an
    /// investigation matches any of them.
    pub filter_rule_id: Option<String>,
    /// Only investigations of signals from detection rules of one of these types, as returned by the count with
    /// `field=rule_type`. Comma-separated values; an investigation matches any of them.
    pub filter_rule_type: Option<String>,
    /// Only investigations of signals with one of these severities: `info`, `low`, `medium`, `high`, or `critical`.
    /// Comma-separated values; an investigation matches any of them.
    pub filter_signal_severity: Option<String>,
    /// Only investigations of signals from one of these sources, as returned by the count with
    /// `field=signal_source`. Comma-separated values; an investigation matches any of them.
    pub filter_signal_source: Option<String>,
    /// Only investigations whose signal has all of these tags, written `key:value`. Comma-separated values; an
    /// investigation must have every one of them.
    pub filter_tags: Option<String>,
    /// Only investigations whose signal has all of these entities. Write each entity as `attribute:value`, matching the
    /// values returned by the count endpoint with `field=entity`. Comma-separated values; an investigation must have
    /// every one of them.
    pub filter_entity: Option<String>,
    /// Sort field, prefixed with `-` for descending: `updated_at`, `severity`, `verdict`, `rule_id`, or `signal_title`.
    /// Defaults to `-updated_at`. `verdict` sorts by severity (`benign`, `suspicious`, `malicious`), so `-verdict` puts
    /// `malicious` first.
    pub sort: Option<String>,
    /// Page number, starting at 1.
    pub page_number: Option<i64>,
    /// Number of investigations per page.
    pub page_size: Option<i64>,
}

impl ListSecurityAgentInvestigationsOptionalParams {
    /// List every investigation of this signal, newest first. Accepts the signal ID in its V1 form, which starts
    /// with `AQ`, or in its longer V3 form, which starts with `Aw`. Investigations carry the V1 form, so their
    /// `signal_id` can differ from the ID you pass. Can't be combined with other filters or with `sort`.
    pub fn filter_signal_id(mut self, value: String) -> Self {
        self.filter_signal_id = Some(value);
        self
    }
    /// Only investigations whose signal title contains this text, case-insensitive.
    pub fn filter_title(mut self, value: String) -> Self {
        self.filter_title = Some(value);
        self
    }
    /// Only investigations last updated at or after this time, as RFC 3339 or milliseconds since the epoch.
    pub fn filter_from(mut self, value: String) -> Self {
        self.filter_from = Some(value);
        self
    }
    /// Only investigations last updated at or before this time, as RFC 3339 or milliseconds since the epoch.
    pub fn filter_to(mut self, value: String) -> Self {
        self.filter_to = Some(value);
        self
    }
    /// Only investigations with one of these verdicts: `benign`, `suspicious`, or `malicious`.
    /// Comma-separated values; an investigation matches any of them.
    pub fn filter_verdict(mut self, value: String) -> Self {
        self.filter_verdict = Some(value);
        self
    }
    /// Only investigations in one of these states: `investigating` or `completed`. Investigations reported as
    /// `failed` match `investigating`. Comma-separated values; an investigation matches any of them.
    pub fn filter_state(mut self, value: String) -> Self {
        self.filter_state = Some(value);
        self
    }
    /// Only investigations of signals from one of these detection rule IDs. Comma-separated values; an
    /// investigation matches any of them.
    pub fn filter_rule_id(mut self, value: String) -> Self {
        self.filter_rule_id = Some(value);
        self
    }
    /// Only investigations of signals from detection rules of one of these types, as returned by the count with
    /// `field=rule_type`. Comma-separated values; an investigation matches any of them.
    pub fn filter_rule_type(mut self, value: String) -> Self {
        self.filter_rule_type = Some(value);
        self
    }
    /// Only investigations of signals with one of these severities: `info`, `low`, `medium`, `high`, or `critical`.
    /// Comma-separated values; an investigation matches any of them.
    pub fn filter_signal_severity(mut self, value: String) -> Self {
        self.filter_signal_severity = Some(value);
        self
    }
    /// Only investigations of signals from one of these sources, as returned by the count with
    /// `field=signal_source`. Comma-separated values; an investigation matches any of them.
    pub fn filter_signal_source(mut self, value: String) -> Self {
        self.filter_signal_source = Some(value);
        self
    }
    /// Only investigations whose signal has all of these tags, written `key:value`. Comma-separated values; an
    /// investigation must have every one of them.
    pub fn filter_tags(mut self, value: String) -> Self {
        self.filter_tags = Some(value);
        self
    }
    /// Only investigations whose signal has all of these entities. Write each entity as `attribute:value`, matching the
    /// values returned by the count endpoint with `field=entity`. Comma-separated values; an investigation must have
    /// every one of them.
    pub fn filter_entity(mut self, value: String) -> Self {
        self.filter_entity = Some(value);
        self
    }
    /// Sort field, prefixed with `-` for descending: `updated_at`, `severity`, `verdict`, `rule_id`, or `signal_title`.
    /// Defaults to `-updated_at`. `verdict` sorts by severity (`benign`, `suspicious`, `malicious`), so `-verdict` puts
    /// `malicious` first.
    pub fn sort(mut self, value: String) -> Self {
        self.sort = Some(value);
        self
    }
    /// Page number, starting at 1.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of investigations per page.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// ListSecurityAgentSituationalKnowledgeOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::list_security_agent_situational_knowledge`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityAgentSituationalKnowledgeOptionalParams {
    /// Filter entries by status (`enabled`, `disabled`, or `pending_approval`).
    /// Comma-separated values match any listed status.
    pub filter_status: Option<String>,
    /// Filter entries that include the specified tag. Searches at most 1,000 entries; a broader search returns `400 Bad Request`.
    pub filter_tag: Option<String>,
    /// Full-text search query across title and content (maximum 256 bytes).
    pub filter_query: Option<String>,
    /// Zero-indexed page number.
    pub page_number: Option<i64>,
    /// Number of situational knowledge entries per page (between 1 and 50).
    pub page_size: Option<i64>,
}

impl ListSecurityAgentSituationalKnowledgeOptionalParams {
    /// Filter entries by status (`enabled`, `disabled`, or `pending_approval`).
    /// Comma-separated values match any listed status.
    pub fn filter_status(mut self, value: String) -> Self {
        self.filter_status = Some(value);
        self
    }
    /// Filter entries that include the specified tag. Searches at most 1,000 entries; a broader search returns `400 Bad Request`.
    pub fn filter_tag(mut self, value: String) -> Self {
        self.filter_tag = Some(value);
        self
    }
    /// Full-text search query across title and content (maximum 256 bytes).
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Zero-indexed page number.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of situational knowledge entries per page (between 1 and 50).
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// ListSecurityAgentSituationalKnowledgeVersionsOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::list_security_agent_situational_knowledge_versions`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityAgentSituationalKnowledgeVersionsOptionalParams {
    /// Zero-indexed page number.
    pub page_number: Option<i64>,
    /// Number of versions per page (between 1 and 50).
    pub page_size: Option<i64>,
}

impl ListSecurityAgentSituationalKnowledgeVersionsOptionalParams {
    /// Zero-indexed page number.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of versions per page (between 1 and 50).
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// AddSecurityAgentOutreachPolicyDomainError is a struct for typed errors of method [`BitsSecurityAnalystAPI::add_security_agent_outreach_policy_domain`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AddSecurityAgentOutreachPolicyDomainError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CountSecurityAgentInvestigationsError is a struct for typed errors of method [`BitsSecurityAnalystAPI::count_security_agent_investigations`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CountSecurityAgentInvestigationsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateSecurityAgentGuidanceError is a struct for typed errors of method [`BitsSecurityAnalystAPI::create_security_agent_guidance`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSecurityAgentGuidanceError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateSecurityAgentSituationalKnowledgeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::create_security_agent_situational_knowledge`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSecurityAgentSituationalKnowledgeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSecurityAgentGuidanceError is a struct for typed errors of method [`BitsSecurityAnalystAPI::delete_security_agent_guidance`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSecurityAgentGuidanceError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSecurityAgentSituationalKnowledgeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::delete_security_agent_situational_knowledge`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSecurityAgentSituationalKnowledgeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSecurityAgentGlobalKnowledgeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::get_security_agent_global_knowledge`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityAgentGlobalKnowledgeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSecurityAgentGuidanceError is a struct for typed errors of method [`BitsSecurityAnalystAPI::get_security_agent_guidance`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityAgentGuidanceError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSecurityAgentInvestigationError is a struct for typed errors of method [`BitsSecurityAnalystAPI::get_security_agent_investigation`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityAgentInvestigationError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSecurityAgentOutreachPolicyError is a struct for typed errors of method [`BitsSecurityAnalystAPI::get_security_agent_outreach_policy`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityAgentOutreachPolicyError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSecurityAgentSituationalKnowledgeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::get_security_agent_situational_knowledge`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityAgentSituationalKnowledgeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityAgentGlobalKnowledgeVersionsError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_global_knowledge_versions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentGlobalKnowledgeVersionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityAgentGuidanceError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_guidance`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentGuidanceError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityAgentGuidanceVersionsError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_guidance_versions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentGuidanceVersionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityAgentInvestigationsError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_investigations`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentInvestigationsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityAgentSituationalKnowledgeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_situational_knowledge`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentSituationalKnowledgeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityAgentSituationalKnowledgeVersionsError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_situational_knowledge_versions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentSituationalKnowledgeVersionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// RemoveSecurityAgentOutreachPolicyDomainError is a struct for typed errors of method [`BitsSecurityAnalystAPI::remove_security_agent_outreach_policy_domain`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RemoveSecurityAgentOutreachPolicyDomainError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSecurityAgentGlobalKnowledgeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::update_security_agent_global_knowledge`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityAgentGlobalKnowledgeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSecurityAgentGuidanceError is a struct for typed errors of method [`BitsSecurityAnalystAPI::update_security_agent_guidance`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityAgentGuidanceError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSecurityAgentOutreachModeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::update_security_agent_outreach_mode`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityAgentOutreachModeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSecurityAgentOutreachPolicyRulesError is a struct for typed errors of method [`BitsSecurityAnalystAPI::update_security_agent_outreach_policy_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityAgentOutreachPolicyRulesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSecurityAgentSituationalKnowledgeError is a struct for typed errors of method [`BitsSecurityAnalystAPI::update_security_agent_situational_knowledge`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityAgentSituationalKnowledgeError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Use the Bits Security Analyst endpoints to find the investigations of your Cloud SIEM signals, read an
/// investigation's verdict and findings, count investigations, and manage organization context, guidance, and
/// analyst configuration.
#[derive(Debug, Clone)]
pub struct BitsSecurityAnalystAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for BitsSecurityAnalystAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl BitsSecurityAnalystAPI {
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

    /// Add one allowed email domain. User outreach is only sent to users whose email domain is allowed. The
    /// domain must be a fully qualified domain name, like `example.com`; it is lowercased before being stored.
    /// An organization can allow at most 20 domains.
    pub async fn add_security_agent_outreach_policy_domain(
        &self,
        body: crate::datadogV2::model::SecurityAgentOutreachDomainAddRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentOutreachPolicyResponse,
        datadog::Error<AddSecurityAgentOutreachPolicyDomainError>,
    > {
        match self
            .add_security_agent_outreach_policy_domain_with_http_info(body)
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

    /// Add one allowed email domain. User outreach is only sent to users whose email domain is allowed. The
    /// domain must be a fully qualified domain name, like `example.com`; it is lowercased before being stored.
    /// An organization can allow at most 20 domains.
    pub async fn add_security_agent_outreach_policy_domain_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentOutreachDomainAddRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>,
        datadog::Error<AddSecurityAgentOutreachPolicyDomainError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.add_security_agent_outreach_policy_domain";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.add_security_agent_outreach_policy_domain' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/outreach_policy/allowed_domains",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>(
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
            let local_entity: Option<AddSecurityAgentOutreachPolicyDomainError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Count completed Bits Security Analyst investigations by the values of one field. Buckets are sorted by
    /// ascending count. With `field=entity` or `field=signal_source`, an investigation counts in the bucket of
    /// each of its entities or sources.
    pub async fn count_security_agent_investigations(
        &self,
        field: crate::datadogV2::model::SecurityAgentInvestigationCountField,
        params: CountSecurityAgentInvestigationsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentInvestigationCountsResponse,
        datadog::Error<CountSecurityAgentInvestigationsError>,
    > {
        match self
            .count_security_agent_investigations_with_http_info(field, params)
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

    /// Count completed Bits Security Analyst investigations by the values of one field. Buckets are sorted by
    /// ascending count. With `field=entity` or `field=signal_source`, an investigation counts in the bucket of
    /// each of its entities or sources.
    pub async fn count_security_agent_investigations_with_http_info(
        &self,
        field: crate::datadogV2::model::SecurityAgentInvestigationCountField,
        params: CountSecurityAgentInvestigationsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentInvestigationCountsResponse>,
        datadog::Error<CountSecurityAgentInvestigationsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.count_security_agent_investigations";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.count_security_agent_investigations' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_title = params.filter_title;
        let filter_from = params.filter_from;
        let filter_to = params.filter_to;
        let filter_verdict = params.filter_verdict;
        let filter_rule_id = params.filter_rule_id;
        let filter_rule_type = params.filter_rule_type;
        let filter_signal_severity = params.filter_signal_severity;
        let filter_signal_source = params.filter_signal_source;
        let filter_tags = params.filter_tags;
        let filter_entity = params.filter_entity;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/investigations/count",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("field", &field.to_string())]);
        if let Some(ref local_query_param) = filter_title {
            local_req_builder =
                local_req_builder.query(&[("filter[title]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_from {
            local_req_builder =
                local_req_builder.query(&[("filter[from]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_to {
            local_req_builder =
                local_req_builder.query(&[("filter[to]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_verdict {
            local_req_builder =
                local_req_builder.query(&[("filter[verdict]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_id {
            local_req_builder =
                local_req_builder.query(&[("filter[rule_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_type {
            local_req_builder =
                local_req_builder.query(&[("filter[rule_type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_signal_severity {
            local_req_builder = local_req_builder
                .query(&[("filter[signal_severity]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_signal_source {
            local_req_builder = local_req_builder
                .query(&[("filter[signal_source]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_tags {
            local_req_builder =
                local_req_builder.query(&[("filter[tags]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity {
            local_req_builder =
                local_req_builder.query(&[("filter[entity]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SecurityAgentInvestigationCountsResponse,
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
            let local_entity: Option<CountSecurityAgentInvestigationsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a Bits Security Analyst guidance entry (playbook or standard operating procedure).
    /// `content` is capped at 30,000 Unicode characters, `name` is capped at 200 bytes and must be
    /// unique within the organization, and `tags` accepts at most 20 `key:value` or `key:*` scopes
    /// (60 bytes each), stored in lowercase. An organization can have at most 5 enabled unscoped (empty `tags`) guidance entries;
    /// creating another returns `409 Conflict`.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn create_security_agent_guidance(
        &self,
        body: crate::datadogV2::model::SecurityAgentGuidanceCreateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGuidanceResponse,
        datadog::Error<CreateSecurityAgentGuidanceError>,
    > {
        match self
            .create_security_agent_guidance_with_http_info(body)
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

    /// Create a Bits Security Analyst guidance entry (playbook or standard operating procedure).
    /// `content` is capped at 30,000 Unicode characters, `name` is capped at 200 bytes and must be
    /// unique within the organization, and `tags` accepts at most 20 `key:value` or `key:*` scopes
    /// (60 bytes each), stored in lowercase. An organization can have at most 5 enabled unscoped (empty `tags`) guidance entries;
    /// creating another returns `409 Conflict`.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn create_security_agent_guidance_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentGuidanceCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGuidanceResponse>,
        datadog::Error<CreateSecurityAgentGuidanceError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_security_agent_guidance";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_security_agent_guidance' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/guidance",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentGuidanceResponse>(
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
            let local_entity: Option<CreateSecurityAgentGuidanceError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a situational knowledge entry for Bits Security Analyst.
    /// Length limits are measured in `UTF-8` bytes: `content` up to 1,000 bytes, `title` up to 200 bytes,
    /// at most 20 tags (60 bytes each), and `applicable_datasource` up to 100 bytes.
    /// Only `enabled` and `disabled` statuses are accepted on creation (defaults to `enabled`).
    pub async fn create_security_agent_situational_knowledge(
        &self,
        body: crate::datadogV2::model::SecurityAgentSituationalKnowledgeCreateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
        datadog::Error<CreateSecurityAgentSituationalKnowledgeError>,
    > {
        match self
            .create_security_agent_situational_knowledge_with_http_info(body)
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

    /// Create a situational knowledge entry for Bits Security Analyst.
    /// Length limits are measured in `UTF-8` bytes: `content` up to 1,000 bytes, `title` up to 200 bytes,
    /// at most 20 tags (60 bytes each), and `applicable_datasource` up to 100 bytes.
    /// Only `enabled` and `disabled` statuses are accepted on creation (defaults to `enabled`).
    pub async fn create_security_agent_situational_knowledge_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentSituationalKnowledgeCreateRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
        >,
        datadog::Error<CreateSecurityAgentSituationalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_security_agent_situational_knowledge";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_security_agent_situational_knowledge' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge",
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
                crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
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
            let local_entity: Option<CreateSecurityAgentSituationalKnowledgeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Soft-delete a Bits Security Analyst guidance entry by ID.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn delete_security_agent_guidance(
        &self,
        guidance_id: String,
    ) -> Result<(), datadog::Error<DeleteSecurityAgentGuidanceError>> {
        match self
            .delete_security_agent_guidance_with_http_info(guidance_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Soft-delete a Bits Security Analyst guidance entry by ID.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn delete_security_agent_guidance_with_http_info(
        &self,
        guidance_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteSecurityAgentGuidanceError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_security_agent_guidance";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_security_agent_guidance' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/guidance/{guidance_id}",
            local_configuration.get_operation_host(local_operation_id),
            guidance_id = datadog::urlencode(guidance_id)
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
            let local_entity: Option<DeleteSecurityAgentGuidanceError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Soft-delete a situational knowledge entry by ID.
    /// Works on `enabled`, `disabled`, and `pending_approval` entries (rejecting AI-suggested memories).
    pub async fn delete_security_agent_situational_knowledge(
        &self,
        knowledge_id: String,
    ) -> Result<(), datadog::Error<DeleteSecurityAgentSituationalKnowledgeError>> {
        match self
            .delete_security_agent_situational_knowledge_with_http_info(knowledge_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Soft-delete a situational knowledge entry by ID.
    /// Works on `enabled`, `disabled`, and `pending_approval` entries (rejecting AI-suggested memories).
    pub async fn delete_security_agent_situational_knowledge_with_http_info(
        &self,
        knowledge_id: String,
    ) -> Result<
        datadog::ResponseContent<()>,
        datadog::Error<DeleteSecurityAgentSituationalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_security_agent_situational_knowledge";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_security_agent_situational_knowledge' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge/{knowledge_id}",
            local_configuration.get_operation_host(local_operation_id),
            knowledge_id = datadog::urlencode(knowledge_id)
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
            let local_entity: Option<DeleteSecurityAgentSituationalKnowledgeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the organization's global knowledge document for Bits Security Analyst.
    /// An organization that has never saved global knowledge returns an empty `content` string with `version` set to `0`.
    pub async fn get_security_agent_global_knowledge(
        &self,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse,
        datadog::Error<GetSecurityAgentGlobalKnowledgeError>,
    > {
        match self
            .get_security_agent_global_knowledge_with_http_info()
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

    /// Get the organization's global knowledge document for Bits Security Analyst.
    /// An organization that has never saved global knowledge returns an empty `content` string with `version` set to `0`.
    pub async fn get_security_agent_global_knowledge_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse>,
        datadog::Error<GetSecurityAgentGlobalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_global_knowledge";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_security_agent_global_knowledge' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/global_knowledge",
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
            match serde_json::from_str::<
                crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse,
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
            let local_entity: Option<GetSecurityAgentGlobalKnowledgeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a single Bits Security Analyst guidance entry by its ID.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn get_security_agent_guidance(
        &self,
        guidance_id: String,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGuidanceResponse,
        datadog::Error<GetSecurityAgentGuidanceError>,
    > {
        match self
            .get_security_agent_guidance_with_http_info(guidance_id)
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

    /// Get a single Bits Security Analyst guidance entry by its ID.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn get_security_agent_guidance_with_http_info(
        &self,
        guidance_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGuidanceResponse>,
        datadog::Error<GetSecurityAgentGuidanceError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_guidance";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_security_agent_guidance' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/guidance/{guidance_id}",
            local_configuration.get_operation_host(local_operation_id),
            guidance_id = datadog::urlencode(guidance_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentGuidanceResponse>(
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
            let local_entity: Option<GetSecurityAgentGuidanceError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a Bits Security Analyst investigation by its ID, with its verdict, conclusion, evidence, steps, and
    /// response suggestions. While the investigation is running, the response has a `Retry-After` header.
    pub async fn get_security_agent_investigation(
        &self,
        investigation_id: String,
        params: GetSecurityAgentInvestigationOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentInvestigationResponse,
        datadog::Error<GetSecurityAgentInvestigationError>,
    > {
        match self
            .get_security_agent_investigation_with_http_info(investigation_id, params)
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

    /// Get a Bits Security Analyst investigation by its ID, with its verdict, conclusion, evidence, steps, and
    /// response suggestions. While the investigation is running, the response has a `Retry-After` header.
    pub async fn get_security_agent_investigation_with_http_info(
        &self,
        investigation_id: String,
        params: GetSecurityAgentInvestigationOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentInvestigationResponse>,
        datadog::Error<GetSecurityAgentInvestigationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_investigation";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_security_agent_investigation' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let fields_investigations = params.fields_investigations;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/investigations/{investigation_id}",
            local_configuration.get_operation_host(local_operation_id),
            investigation_id = datadog::urlencode(investigation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local) = fields_investigations {
            local_req_builder = local_req_builder.query(&[(
                "fields[investigations]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentInvestigationResponse>(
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
            let local_entity: Option<GetSecurityAgentInvestigationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the organization's user outreach policy for Bits Security Analyst: the outreach mode, the per-rule
    /// automation state, the allowed email domains that user outreach can be sent to, and, for the caller, domains
    /// that could be allowed next.
    pub async fn get_security_agent_outreach_policy(
        &self,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentOutreachPolicyResponse,
        datadog::Error<GetSecurityAgentOutreachPolicyError>,
    > {
        match self
            .get_security_agent_outreach_policy_with_http_info()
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

    /// Get the organization's user outreach policy for Bits Security Analyst: the outreach mode, the per-rule
    /// automation state, the allowed email domains that user outreach can be sent to, and, for the caller, domains
    /// that could be allowed next.
    pub async fn get_security_agent_outreach_policy_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>,
        datadog::Error<GetSecurityAgentOutreachPolicyError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_outreach_policy";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_security_agent_outreach_policy' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/outreach_policy",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>(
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
            let local_entity: Option<GetSecurityAgentOutreachPolicyError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a single situational knowledge entry by its ID, including its current `version` and `provenance`.
    /// If pending suggestions are not enabled for your organization, a `pending_approval` entry returns `404 Not Found`.
    pub async fn get_security_agent_situational_knowledge(
        &self,
        knowledge_id: String,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
        datadog::Error<GetSecurityAgentSituationalKnowledgeError>,
    > {
        match self
            .get_security_agent_situational_knowledge_with_http_info(knowledge_id)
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

    /// Get a single situational knowledge entry by its ID, including its current `version` and `provenance`.
    /// If pending suggestions are not enabled for your organization, a `pending_approval` entry returns `404 Not Found`.
    pub async fn get_security_agent_situational_knowledge_with_http_info(
        &self,
        knowledge_id: String,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
        >,
        datadog::Error<GetSecurityAgentSituationalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_situational_knowledge";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_security_agent_situational_knowledge' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge/{knowledge_id}",
            local_configuration.get_operation_host(local_operation_id),
            knowledge_id = datadog::urlencode(knowledge_id)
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
                crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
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
            let local_entity: Option<GetSecurityAgentSituationalKnowledgeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the append-only version history of the organization's global knowledge document, ordered newest first.
    /// `meta.page.total_filtered_count` is the total number of saved versions across all pages.
    pub async fn list_security_agent_global_knowledge_versions(
        &self,
        params: ListSecurityAgentGlobalKnowledgeVersionsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGlobalKnowledgeVersionsResponse,
        datadog::Error<ListSecurityAgentGlobalKnowledgeVersionsError>,
    > {
        match self
            .list_security_agent_global_knowledge_versions_with_http_info(params)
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

    /// List the append-only version history of the organization's global knowledge document, ordered newest first.
    /// `meta.page.total_filtered_count` is the total number of saved versions across all pages.
    pub async fn list_security_agent_global_knowledge_versions_with_http_info(
        &self,
        params: ListSecurityAgentGlobalKnowledgeVersionsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentGlobalKnowledgeVersionsResponse,
        >,
        datadog::Error<ListSecurityAgentGlobalKnowledgeVersionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_global_knowledge_versions";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_agent_global_knowledge_versions' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/global_knowledge/versions",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SecurityAgentGlobalKnowledgeVersionsResponse,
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
            let local_entity: Option<ListSecurityAgentGlobalKnowledgeVersionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List Bits Security Analyst guidance entries (playbooks and standard operating procedures).
    /// Supports filtering by status, tag, and full-text query, with zero-indexed offset pagination.
    /// `meta.page.total_filtered_count` is the total number of matching guidance entries across all pages.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn list_security_agent_guidance(
        &self,
        params: ListSecurityAgentGuidanceOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGuidanceListResponse,
        datadog::Error<ListSecurityAgentGuidanceError>,
    > {
        match self
            .list_security_agent_guidance_with_http_info(params)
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

    /// List Bits Security Analyst guidance entries (playbooks and standard operating procedures).
    /// Supports filtering by status, tag, and full-text query, with zero-indexed offset pagination.
    /// `meta.page.total_filtered_count` is the total number of matching guidance entries across all pages.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn list_security_agent_guidance_with_http_info(
        &self,
        params: ListSecurityAgentGuidanceOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGuidanceListResponse>,
        datadog::Error<ListSecurityAgentGuidanceError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_guidance";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_agent_guidance' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_status = params.filter_status;
        let filter_tag = params.filter_tag;
        let filter_query = params.filter_query;
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/guidance",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_status {
            local_req_builder =
                local_req_builder.query(&[("filter[status]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_tag {
            local_req_builder =
                local_req_builder.query(&[("filter[tag]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentGuidanceListResponse>(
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
            let local_entity: Option<ListSecurityAgentGuidanceError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the append-only version history of a Bits Security Analyst guidance entry, ordered newest first.
    /// `meta.page.total_filtered_count` is the total number of versions across all pages.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn list_security_agent_guidance_versions(
        &self,
        guidance_id: String,
        params: ListSecurityAgentGuidanceVersionsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGuidanceVersionsResponse,
        datadog::Error<ListSecurityAgentGuidanceVersionsError>,
    > {
        match self
            .list_security_agent_guidance_versions_with_http_info(guidance_id, params)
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

    /// List the append-only version history of a Bits Security Analyst guidance entry, ordered newest first.
    /// `meta.page.total_filtered_count` is the total number of versions across all pages.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn list_security_agent_guidance_versions_with_http_info(
        &self,
        guidance_id: String,
        params: ListSecurityAgentGuidanceVersionsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGuidanceVersionsResponse>,
        datadog::Error<ListSecurityAgentGuidanceVersionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_guidance_versions";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_agent_guidance_versions' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/guidance/{guidance_id}/versions",
            local_configuration.get_operation_host(local_operation_id),
            guidance_id = datadog::urlencode(guidance_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SecurityAgentGuidanceVersionsResponse,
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
            let local_entity: Option<ListSecurityAgentGuidanceVersionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List Bits Security Analyst investigations.
    ///
    /// Without `filter[signal_id]`, returns the latest investigation of each signal, filtered, sorted, and paginated.
    /// With `filter[signal_id]`, returns every investigation of that signal, newest first. When the signal has no
    /// investigation, the first page carries `meta.reason`, which says why.
    pub async fn list_security_agent_investigations(
        &self,
        params: ListSecurityAgentInvestigationsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentInvestigationsListResponse,
        datadog::Error<ListSecurityAgentInvestigationsError>,
    > {
        match self
            .list_security_agent_investigations_with_http_info(params)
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

    /// List Bits Security Analyst investigations.
    ///
    /// Without `filter[signal_id]`, returns the latest investigation of each signal, filtered, sorted, and paginated.
    /// With `filter[signal_id]`, returns every investigation of that signal, newest first. When the signal has no
    /// investigation, the first page carries `meta.reason`, which says why.
    pub async fn list_security_agent_investigations_with_http_info(
        &self,
        params: ListSecurityAgentInvestigationsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentInvestigationsListResponse>,
        datadog::Error<ListSecurityAgentInvestigationsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_investigations";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_agent_investigations' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_signal_id = params.filter_signal_id;
        let filter_title = params.filter_title;
        let filter_from = params.filter_from;
        let filter_to = params.filter_to;
        let filter_verdict = params.filter_verdict;
        let filter_state = params.filter_state;
        let filter_rule_id = params.filter_rule_id;
        let filter_rule_type = params.filter_rule_type;
        let filter_signal_severity = params.filter_signal_severity;
        let filter_signal_source = params.filter_signal_source;
        let filter_tags = params.filter_tags;
        let filter_entity = params.filter_entity;
        let sort = params.sort;
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/investigations",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_signal_id {
            local_req_builder =
                local_req_builder.query(&[("filter[signal_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_title {
            local_req_builder =
                local_req_builder.query(&[("filter[title]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_from {
            local_req_builder =
                local_req_builder.query(&[("filter[from]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_to {
            local_req_builder =
                local_req_builder.query(&[("filter[to]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_verdict {
            local_req_builder =
                local_req_builder.query(&[("filter[verdict]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_state {
            local_req_builder =
                local_req_builder.query(&[("filter[state]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_id {
            local_req_builder =
                local_req_builder.query(&[("filter[rule_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_type {
            local_req_builder =
                local_req_builder.query(&[("filter[rule_type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_signal_severity {
            local_req_builder = local_req_builder
                .query(&[("filter[signal_severity]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_signal_source {
            local_req_builder = local_req_builder
                .query(&[("filter[signal_source]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_tags {
            local_req_builder =
                local_req_builder.query(&[("filter[tags]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity {
            local_req_builder =
                local_req_builder.query(&[("filter[entity]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SecurityAgentInvestigationsListResponse,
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
            let local_entity: Option<ListSecurityAgentInvestigationsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List situational knowledge entries and AI-suggested memories for Bits Security Analyst.
    /// Supports filtering by status, tag, and full-text query, with zero-indexed offset pagination.
    /// `meta.page.total_filtered_count` is the total number of matching entries across all pages.
    /// `filter[tag]` searches at most 1,000 entries and returns `400 Bad Request` when more would need to be searched;
    /// narrow the request with `filter[query]` or `filter[status]`.
    /// If pending suggestions are not enabled for your organization, the list omits `pending_approval` entries and
    /// does not count them.
    pub async fn list_security_agent_situational_knowledge(
        &self,
        params: ListSecurityAgentSituationalKnowledgeOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSituationalKnowledgeListResponse,
        datadog::Error<ListSecurityAgentSituationalKnowledgeError>,
    > {
        match self
            .list_security_agent_situational_knowledge_with_http_info(params)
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

    /// List situational knowledge entries and AI-suggested memories for Bits Security Analyst.
    /// Supports filtering by status, tag, and full-text query, with zero-indexed offset pagination.
    /// `meta.page.total_filtered_count` is the total number of matching entries across all pages.
    /// `filter[tag]` searches at most 1,000 entries and returns `400 Bad Request` when more would need to be searched;
    /// narrow the request with `filter[query]` or `filter[status]`.
    /// If pending suggestions are not enabled for your organization, the list omits `pending_approval` entries and
    /// does not count them.
    pub async fn list_security_agent_situational_knowledge_with_http_info(
        &self,
        params: ListSecurityAgentSituationalKnowledgeOptionalParams,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentSituationalKnowledgeListResponse,
        >,
        datadog::Error<ListSecurityAgentSituationalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_situational_knowledge";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_agent_situational_knowledge' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_status = params.filter_status;
        let filter_tag = params.filter_tag;
        let filter_query = params.filter_query;
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_status {
            local_req_builder =
                local_req_builder.query(&[("filter[status]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_tag {
            local_req_builder =
                local_req_builder.query(&[("filter[tag]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SecurityAgentSituationalKnowledgeListResponse,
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
            let local_entity: Option<ListSecurityAgentSituationalKnowledgeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the append-only version history of a situational knowledge entry, ordered newest first.
    /// `meta.page.total_filtered_count` is the total number of versions across all pages.
    /// If pending suggestions are not enabled for your organization, a `pending_approval` entry returns `404 Not Found`.
    pub async fn list_security_agent_situational_knowledge_versions(
        &self,
        knowledge_id: String,
        params: ListSecurityAgentSituationalKnowledgeVersionsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSituationalKnowledgeVersionsResponse,
        datadog::Error<ListSecurityAgentSituationalKnowledgeVersionsError>,
    > {
        match self
            .list_security_agent_situational_knowledge_versions_with_http_info(knowledge_id, params)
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

    /// List the append-only version history of a situational knowledge entry, ordered newest first.
    /// `meta.page.total_filtered_count` is the total number of versions across all pages.
    /// If pending suggestions are not enabled for your organization, a `pending_approval` entry returns `404 Not Found`.
    pub async fn list_security_agent_situational_knowledge_versions_with_http_info(
        &self,
        knowledge_id: String,
        params: ListSecurityAgentSituationalKnowledgeVersionsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentSituationalKnowledgeVersionsResponse,
        >,
        datadog::Error<ListSecurityAgentSituationalKnowledgeVersionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_situational_knowledge_versions";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_agent_situational_knowledge_versions' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge/{knowledge_id}/versions",
            local_configuration.get_operation_host(local_operation_id), knowledge_id=
            datadog::urlencode(knowledge_id)
            );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SecurityAgentSituationalKnowledgeVersionsResponse,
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
            let local_entity: Option<ListSecurityAgentSituationalKnowledgeVersionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Remove one allowed email domain, by its name.
    pub async fn remove_security_agent_outreach_policy_domain(
        &self,
        domain: String,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentOutreachPolicyResponse,
        datadog::Error<RemoveSecurityAgentOutreachPolicyDomainError>,
    > {
        match self
            .remove_security_agent_outreach_policy_domain_with_http_info(domain)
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

    /// Remove one allowed email domain, by its name.
    pub async fn remove_security_agent_outreach_policy_domain_with_http_info(
        &self,
        domain: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>,
        datadog::Error<RemoveSecurityAgentOutreachPolicyDomainError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.remove_security_agent_outreach_policy_domain";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.remove_security_agent_outreach_policy_domain' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/outreach_policy/allowed_domains/{domain}",
            local_configuration.get_operation_host(local_operation_id),
            domain = datadog::urlencode(domain)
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>(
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
            let local_entity: Option<RemoveSecurityAgentOutreachPolicyDomainError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update the organization's global knowledge document for Bits Security Analyst by appending a new version.
    /// The `content` field is capped at 10,000 bytes (`UTF-8` byte length). Passing an empty string clears the document.
    pub async fn update_security_agent_global_knowledge(
        &self,
        body: crate::datadogV2::model::SecurityAgentGlobalKnowledgeUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse,
        datadog::Error<UpdateSecurityAgentGlobalKnowledgeError>,
    > {
        match self
            .update_security_agent_global_knowledge_with_http_info(body)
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

    /// Update the organization's global knowledge document for Bits Security Analyst by appending a new version.
    /// The `content` field is capped at 10,000 bytes (`UTF-8` byte length). Passing an empty string clears the document.
    pub async fn update_security_agent_global_knowledge_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentGlobalKnowledgeUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse>,
        datadog::Error<UpdateSecurityAgentGlobalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_global_knowledge";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_security_agent_global_knowledge' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/global_knowledge",
            local_configuration.get_operation_host(local_operation_id)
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
                crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse,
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
            let local_entity: Option<UpdateSecurityAgentGlobalKnowledgeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update an existing Bits Security Analyst guidance entry by appending a new version.
    /// Provide `expected_version` for optimistic concurrency control; a mismatch returns `409 Conflict`.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn update_security_agent_guidance(
        &self,
        guidance_id: String,
        body: crate::datadogV2::model::SecurityAgentGuidanceUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentGuidanceResponse,
        datadog::Error<UpdateSecurityAgentGuidanceError>,
    > {
        match self
            .update_security_agent_guidance_with_http_info(guidance_id, body)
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

    /// Update an existing Bits Security Analyst guidance entry by appending a new version.
    /// Provide `expected_version` for optimistic concurrency control; a mismatch returns `409 Conflict`.
    ///
    /// **Note**: Bits Security Analyst uses guidance entries during investigations only when playbooks are enabled
    /// for your organization. To enable playbooks, contact [Datadog support](<https://docs.datadoghq.com/help/>).
    pub async fn update_security_agent_guidance_with_http_info(
        &self,
        guidance_id: String,
        body: crate::datadogV2::model::SecurityAgentGuidanceUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGuidanceResponse>,
        datadog::Error<UpdateSecurityAgentGuidanceError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_guidance";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_security_agent_guidance' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/guidance/{guidance_id}",
            local_configuration.get_operation_host(local_operation_id),
            guidance_id = datadog::urlencode(guidance_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentGuidanceResponse>(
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
            let local_entity: Option<UpdateSecurityAgentGuidanceError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Set the organization's outreach mode: `off` (no user outreach), `manual` (outreach is only sent when an
    /// analyst triggers it), or `automated` (rules with outreach enabled auto-send automated interviews to users
    /// whose email domain is allowed).
    pub async fn update_security_agent_outreach_mode(
        &self,
        body: crate::datadogV2::model::SecurityAgentOutreachModeUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentOutreachModeResponse,
        datadog::Error<UpdateSecurityAgentOutreachModeError>,
    > {
        match self
            .update_security_agent_outreach_mode_with_http_info(body)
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

    /// Set the organization's outreach mode: `off` (no user outreach), `manual` (outreach is only sent when an
    /// analyst triggers it), or `automated` (rules with outreach enabled auto-send automated interviews to users
    /// whose email domain is allowed).
    pub async fn update_security_agent_outreach_mode_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentOutreachModeUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentOutreachModeResponse>,
        datadog::Error<UpdateSecurityAgentOutreachModeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_outreach_mode";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_security_agent_outreach_mode' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/outreach_policy",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentOutreachModeResponse>(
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
            let local_entity: Option<UpdateSecurityAgentOutreachModeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Upsert the outreach automation state of detection rules. Each rule in the request gets the given state;
    /// rules not in the request keep their state. A rule with `is_enabled: true` auto-sends automated interviews
    /// in `automated` mode.
    pub async fn update_security_agent_outreach_policy_rules(
        &self,
        body: crate::datadogV2::model::SecurityAgentOutreachRulesUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentOutreachPolicyResponse,
        datadog::Error<UpdateSecurityAgentOutreachPolicyRulesError>,
    > {
        match self
            .update_security_agent_outreach_policy_rules_with_http_info(body)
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

    /// Upsert the outreach automation state of detection rules. Each rule in the request gets the given state;
    /// rules not in the request keep their state. A rule with `is_enabled: true` auto-sends automated interviews
    /// in `automated` mode.
    pub async fn update_security_agent_outreach_policy_rules_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentOutreachRulesUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>,
        datadog::Error<UpdateSecurityAgentOutreachPolicyRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_outreach_policy_rules";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_security_agent_outreach_policy_rules' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/outreach_policy/rules",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentOutreachPolicyResponse>(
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
            let local_entity: Option<UpdateSecurityAgentOutreachPolicyRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update an existing situational knowledge entry by appending a new version.
    /// Setting `status` to `enabled` on a `pending_approval` entry approves the AI-suggested memory; approving
    /// requires `expected_version`, and an approval without it returns `400 Bad Request`.
    /// Provide `expected_version` for optimistic concurrency control; a mismatch returns `409 Conflict`.
    /// Omitted fields are left unchanged. Pass `null` for `expires_at` or `applicable_datasource` to clear it.
    /// If pending suggestions are not enabled for your organization, a `pending_approval` entry returns `404 Not Found`.
    pub async fn update_security_agent_situational_knowledge(
        &self,
        knowledge_id: String,
        body: crate::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
        datadog::Error<UpdateSecurityAgentSituationalKnowledgeError>,
    > {
        match self
            .update_security_agent_situational_knowledge_with_http_info(knowledge_id, body)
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

    /// Update an existing situational knowledge entry by appending a new version.
    /// Setting `status` to `enabled` on a `pending_approval` entry approves the AI-suggested memory; approving
    /// requires `expected_version`, and an approval without it returns `400 Bad Request`.
    /// Provide `expected_version` for optimistic concurrency control; a mismatch returns `409 Conflict`.
    /// Omitted fields are left unchanged. Pass `null` for `expires_at` or `applicable_datasource` to clear it.
    /// If pending suggestions are not enabled for your organization, a `pending_approval` entry returns `404 Not Found`.
    pub async fn update_security_agent_situational_knowledge_with_http_info(
        &self,
        knowledge_id: String,
        body: crate::datadogV2::model::SecurityAgentSituationalKnowledgeUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
        >,
        datadog::Error<UpdateSecurityAgentSituationalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_situational_knowledge";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_security_agent_situational_knowledge' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge/{knowledge_id}",
            local_configuration.get_operation_host(local_operation_id),
            knowledge_id = datadog::urlencode(knowledge_id)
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
                crate::datadogV2::model::SecurityAgentSituationalKnowledgeResponse,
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
            let local_entity: Option<UpdateSecurityAgentSituationalKnowledgeError> =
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
