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
    /// Attributes to return, comma-separated. Defaults to every attribute except `verdict_reasoning`,
    /// `step_details`, `process_lineage`, and `context_knowledge`, which are only returned when requested.
    pub fields_investigations:
        Option<Vec<crate::datadogV2::model::SecurityAgentInvestigationField>>,
}

impl GetSecurityAgentInvestigationOptionalParams {
    /// Attributes to return, comma-separated. Defaults to every attribute except `verdict_reasoning`,
    /// `step_details`, `process_lineage`, and `context_knowledge`, which are only returned when requested.
    pub fn fields_investigations(
        mut self,
        value: Vec<crate::datadogV2::model::SecurityAgentInvestigationField>,
    ) -> Self {
        self.fields_investigations = Some(value);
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
    /// Keyword filter on title and content, at most 256 characters. An empty value returns `400`. A whitespace-only
    /// value is read as no keyword filter.
    pub filter_query: Option<String>,
    /// Only return entries with this status.
    pub filter_status: Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus>,
    /// Only return the entries with these IDs. Repeat the parameter for several entries, at most 100. An empty value returns `400`.
    pub filter_id: Option<Vec<String>>,
    /// Only return entries whose current version was saved by one of these users. Repeat the parameter for several users, at most 100. An empty value returns `400`.
    pub filter_author_uuid: Option<Vec<String>>,
    /// Only return entries that expire before this time. Entries that never expire are left out.
    pub filter_expires_before: Option<chrono::DateTime<chrono::Utc>>,
    /// Only return entries that expire at or after this time, and entries that never expire.
    pub filter_expires_after: Option<chrono::DateTime<chrono::Utc>>,
    /// Sort field, prefixed with `-` for descending. `title` sorts by title, or by content for entries without a
    /// title.
    pub sort: Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeSort>,
    /// Page number, starting at 1.
    pub page_number: Option<i64>,
    /// Number of entries per page, at most 50. Larger values return `400`.
    pub page_size: Option<i64>,
}

impl ListSecurityAgentSituationalKnowledgeOptionalParams {
    /// Keyword filter on title and content, at most 256 characters. An empty value returns `400`. A whitespace-only
    /// value is read as no keyword filter.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Only return entries with this status.
    pub fn filter_status(
        mut self,
        value: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
    ) -> Self {
        self.filter_status = Some(value);
        self
    }
    /// Only return the entries with these IDs. Repeat the parameter for several entries, at most 100. An empty value returns `400`.
    pub fn filter_id(mut self, value: Vec<String>) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Only return entries whose current version was saved by one of these users. Repeat the parameter for several users, at most 100. An empty value returns `400`.
    pub fn filter_author_uuid(mut self, value: Vec<String>) -> Self {
        self.filter_author_uuid = Some(value);
        self
    }
    /// Only return entries that expire before this time. Entries that never expire are left out.
    pub fn filter_expires_before(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.filter_expires_before = Some(value);
        self
    }
    /// Only return entries that expire at or after this time, and entries that never expire.
    pub fn filter_expires_after(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.filter_expires_after = Some(value);
        self
    }
    /// Sort field, prefixed with `-` for descending. `title` sorts by title, or by content for entries without a
    /// title.
    pub fn sort(
        mut self,
        value: crate::datadogV2::model::SecurityAgentSituationalKnowledgeSort,
    ) -> Self {
        self.sort = Some(value);
        self
    }
    /// Page number, starting at 1.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of entries per page, at most 50. Larger values return `400`.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// ListSecurityAgentSkillsOptionalParams is a struct for passing parameters to the method [`BitsSecurityAnalystAPI::list_security_agent_skills`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityAgentSkillsOptionalParams {
    /// Only return skills with this status.
    pub filter_status: Option<crate::datadogV2::model::SecurityAgentSkillStatus>,
    /// Page number, starting at 1.
    pub page_number: Option<i64>,
    /// Number of skills per page, at most 50. Larger values return `400`.
    pub page_size: Option<i64>,
}

impl ListSecurityAgentSkillsOptionalParams {
    /// Only return skills with this status.
    pub fn filter_status(
        mut self,
        value: crate::datadogV2::model::SecurityAgentSkillStatus,
    ) -> Self {
        self.filter_status = Some(value);
        self
    }
    /// Page number, starting at 1.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Number of skills per page, at most 50. Larger values return `400`.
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

/// CreateSecurityAgentInvestigationError is a struct for typed errors of method [`BitsSecurityAnalystAPI::create_security_agent_investigation`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSecurityAgentInvestigationError {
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

/// CreateSecurityAgentSkillError is a struct for typed errors of method [`BitsSecurityAnalystAPI::create_security_agent_skill`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSecurityAgentSkillError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSecurityAgentIntegrationConnectionError is a struct for typed errors of method [`BitsSecurityAnalystAPI::delete_security_agent_integration_connection`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSecurityAgentIntegrationConnectionError {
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

/// DeleteSecurityAgentSkillError is a struct for typed errors of method [`BitsSecurityAnalystAPI::delete_security_agent_skill`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSecurityAgentSkillError {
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

/// GetSecurityAgentIntegrationConnectionError is a struct for typed errors of method [`BitsSecurityAnalystAPI::get_security_agent_integration_connection`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityAgentIntegrationConnectionError {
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

/// GetSecurityAgentSkillError is a struct for typed errors of method [`BitsSecurityAnalystAPI::get_security_agent_skill`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityAgentSkillError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityAgentIntegrationConnectionsError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_integration_connections`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentIntegrationConnectionsError {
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

/// ListSecurityAgentSkillsError is a struct for typed errors of method [`BitsSecurityAnalystAPI::list_security_agent_skills`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityAgentSkillsError {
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

/// UpdateSecurityAgentIntegrationConnectionError is a struct for typed errors of method [`BitsSecurityAnalystAPI::update_security_agent_integration_connection`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityAgentIntegrationConnectionError {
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

/// UpdateSecurityAgentSkillError is a struct for typed errors of method [`BitsSecurityAnalystAPI::update_security_agent_skill`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityAgentSkillError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Use the Bits Security Analyst endpoints to start investigations of your Cloud SIEM signals, find their
/// investigations, read an investigation's verdict and findings, and count investigations. Manage the
/// organization context Bits Security Analyst reads in every investigation.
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

    /// Start a Bits Security Analyst investigation of a signal, or get its investigation if it already has one.
    ///
    /// If the signal already has an investigation, in any state, the response has its latest investigation.
    /// Otherwise, an investigation starts, and the response has the new investigation in the `investigating` state.
    /// Set `rerun` to `true` to start a new investigation of a signal that already has one. If the signal's
    /// investigation is still running, the response has that investigation, and no new one starts.
    /// While the investigation is `investigating`, the response has a `Retry-After` header.
    /// The investigation is available right away from `GET /api/v2/security_monitoring/security_agent/investigations/{investigation_id}`.
    ///
    /// The response doesn't have the investigation's content: `conclusion`, `signal`, `key_entities`, `key_evidence`,
    /// `steps`, and `response_suggestions`. To get these attributes, get the investigation by its ID.
    ///
    /// This endpoint is rate limited to 30 requests per minute per organization. Every investigation it starts,
    /// including a rerun, counts toward the organization's monthly investigation limit. Starting an investigation
    /// returns `429` with the code `monthly_limit_reached` after the organization reaches that limit.
    pub async fn create_security_agent_investigation(
        &self,
        body: crate::datadogV2::model::SecurityAgentInvestigationCreateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentInvestigationResponse,
        datadog::Error<CreateSecurityAgentInvestigationError>,
    > {
        match self
            .create_security_agent_investigation_with_http_info(body)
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

    /// Start a Bits Security Analyst investigation of a signal, or get its investigation if it already has one.
    ///
    /// If the signal already has an investigation, in any state, the response has its latest investigation.
    /// Otherwise, an investigation starts, and the response has the new investigation in the `investigating` state.
    /// Set `rerun` to `true` to start a new investigation of a signal that already has one. If the signal's
    /// investigation is still running, the response has that investigation, and no new one starts.
    /// While the investigation is `investigating`, the response has a `Retry-After` header.
    /// The investigation is available right away from `GET /api/v2/security_monitoring/security_agent/investigations/{investigation_id}`.
    ///
    /// The response doesn't have the investigation's content: `conclusion`, `signal`, `key_entities`, `key_evidence`,
    /// `steps`, and `response_suggestions`. To get these attributes, get the investigation by its ID.
    ///
    /// This endpoint is rate limited to 30 requests per minute per organization. Every investigation it starts,
    /// including a rerun, counts toward the organization's monthly investigation limit. Starting an investigation
    /// returns `429` with the code `monthly_limit_reached` after the organization reaches that limit.
    pub async fn create_security_agent_investigation_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentInvestigationCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentInvestigationResponse>,
        datadog::Error<CreateSecurityAgentInvestigationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_security_agent_investigation";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/investigations",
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
            let local_entity: Option<CreateSecurityAgentInvestigationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a situational knowledge entry (a context entry, shown as Situational Context in Datadog).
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

    /// Create a situational knowledge entry (a context entry, shown as Situational Context in Datadog).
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

    /// Create a skill (also called a playbook).
    pub async fn create_security_agent_skill(
        &self,
        body: crate::datadogV2::model::SecurityAgentSkillCreateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSkillResponse,
        datadog::Error<CreateSecurityAgentSkillError>,
    > {
        match self.create_security_agent_skill_with_http_info(body).await {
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

    /// Create a skill (also called a playbook).
    pub async fn create_security_agent_skill_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentSkillCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentSkillResponse>,
        datadog::Error<CreateSecurityAgentSkillError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_security_agent_skill";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/skills",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentSkillResponse>(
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
            let local_entity: Option<CreateSecurityAgentSkillError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Stop using a connection for an external tool. The connection itself is not deleted. If you can edit it and no
    /// other tool uses it, Bits Security Analyst also loses its access to it. Bits Security Analyst no longer investigates
    /// the signals of a tool that needs a connection for investigations, such as CrowdStrike or SentinelOne.
    pub async fn delete_security_agent_integration_connection(
        &self,
        source: String,
    ) -> Result<(), datadog::Error<DeleteSecurityAgentIntegrationConnectionError>> {
        match self
            .delete_security_agent_integration_connection_with_http_info(source)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Stop using a connection for an external tool. The connection itself is not deleted. If you can edit it and no
    /// other tool uses it, Bits Security Analyst also loses its access to it. Bits Security Analyst no longer investigates
    /// the signals of a tool that needs a connection for investigations, such as CrowdStrike or SentinelOne.
    pub async fn delete_security_agent_integration_connection_with_http_info(
        &self,
        source: String,
    ) -> Result<
        datadog::ResponseContent<()>,
        datadog::Error<DeleteSecurityAgentIntegrationConnectionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_security_agent_integration_connection";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/integration_connections/{source}",
            local_configuration.get_operation_host(local_operation_id),
            source = datadog::urlencode(source)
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
            let local_entity: Option<DeleteSecurityAgentIntegrationConnectionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a situational knowledge entry (a context entry, shown as Situational Context in Datadog).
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

    /// Delete a situational knowledge entry (a context entry, shown as Situational Context in Datadog).
    pub async fn delete_security_agent_situational_knowledge_with_http_info(
        &self,
        knowledge_id: String,
    ) -> Result<
        datadog::ResponseContent<()>,
        datadog::Error<DeleteSecurityAgentSituationalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_security_agent_situational_knowledge";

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

    /// Delete a skill (also called a playbook).
    pub async fn delete_security_agent_skill(
        &self,
        knowledge_id: String,
    ) -> Result<(), datadog::Error<DeleteSecurityAgentSkillError>> {
        match self
            .delete_security_agent_skill_with_http_info(knowledge_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a skill (also called a playbook).
    pub async fn delete_security_agent_skill_with_http_info(
        &self,
        knowledge_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteSecurityAgentSkillError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_security_agent_skill";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/skills/{knowledge_id}",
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
            let local_entity: Option<DeleteSecurityAgentSkillError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the organization's global knowledge, shown as General Org Context in Datadog: one free-text document that
    /// Bits Security Analyst reads in every investigation.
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

    /// Get the organization's global knowledge, shown as General Org Context in Datadog: one free-text document that
    /// Bits Security Analyst reads in every investigation.
    pub async fn get_security_agent_global_knowledge_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse>,
        datadog::Error<GetSecurityAgentGlobalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_global_knowledge";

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

    /// Get the Action Platform connection that Bits Security Analyst uses for an external tool.
    pub async fn get_security_agent_integration_connection(
        &self,
        source: String,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentIntegrationConnectionResponse,
        datadog::Error<GetSecurityAgentIntegrationConnectionError>,
    > {
        match self
            .get_security_agent_integration_connection_with_http_info(source)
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

    /// Get the Action Platform connection that Bits Security Analyst uses for an external tool.
    pub async fn get_security_agent_integration_connection_with_http_info(
        &self,
        source: String,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentIntegrationConnectionResponse,
        >,
        datadog::Error<GetSecurityAgentIntegrationConnectionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_integration_connection";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/integration_connections/{source}",
            local_configuration.get_operation_host(local_operation_id),
            source = datadog::urlencode(source)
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
                crate::datadogV2::model::SecurityAgentIntegrationConnectionResponse,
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
            let local_entity: Option<GetSecurityAgentIntegrationConnectionError> =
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
    /// response suggestions. To also get the full reasoning behind the verdict, the analysis of each step, the
    /// process trees, or the context knowledge the verdict used, request `verdict_reasoning`, `step_details`,
    /// `process_lineage`, or `context_knowledge` in `fields[investigations]`. While the investigation is running,
    /// the response has a `Retry-After` header.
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
    /// response suggestions. To also get the full reasoning behind the verdict, the analysis of each step, the
    /// process trees, or the context knowledge the verdict used, request `verdict_reasoning`, `step_details`,
    /// `process_lineage`, or `context_knowledge` in `fields[investigations]`. While the investigation is running,
    /// the response has a `Retry-After` header.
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

    /// Get a situational knowledge entry (a context entry, shown as Situational Context in Datadog) by its ID.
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

    /// Get a situational knowledge entry (a context entry, shown as Situational Context in Datadog) by its ID.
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

    /// Get a skill (also called a playbook) by its ID.
    pub async fn get_security_agent_skill(
        &self,
        knowledge_id: String,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSkillResponse,
        datadog::Error<GetSecurityAgentSkillError>,
    > {
        match self
            .get_security_agent_skill_with_http_info(knowledge_id)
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

    /// Get a skill (also called a playbook) by its ID.
    pub async fn get_security_agent_skill_with_http_info(
        &self,
        knowledge_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentSkillResponse>,
        datadog::Error<GetSecurityAgentSkillError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_agent_skill";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/skills/{knowledge_id}",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentSkillResponse>(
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
            let local_entity: Option<GetSecurityAgentSkillError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the Action Platform connection that Bits Security Analyst uses for each external tool. A tool with no
    /// connection is not in the list.
    pub async fn list_security_agent_integration_connections(
        &self,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentIntegrationConnectionListResponse,
        datadog::Error<ListSecurityAgentIntegrationConnectionsError>,
    > {
        match self
            .list_security_agent_integration_connections_with_http_info()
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

    /// List the Action Platform connection that Bits Security Analyst uses for each external tool. A tool with no
    /// connection is not in the list.
    pub async fn list_security_agent_integration_connections_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentIntegrationConnectionListResponse,
        >,
        datadog::Error<ListSecurityAgentIntegrationConnectionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_integration_connections";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/integration_connections",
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
                crate::datadogV2::model::SecurityAgentIntegrationConnectionListResponse,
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
            let local_entity: Option<ListSecurityAgentIntegrationConnectionsError> =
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

    /// List the organization's situational knowledge (context entries, shown as Situational Context in Datadog):
    /// short notes Bits Security Analyst reads when they apply to an investigation.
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

    /// List the organization's situational knowledge (context entries, shown as Situational Context in Datadog):
    /// short notes Bits Security Analyst reads when they apply to an investigation.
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

        // unbox and build optional parameters
        let filter_query = params.filter_query;
        let filter_status = params.filter_status;
        let filter_id = params.filter_id;
        let filter_author_uuid = params.filter_author_uuid;
        let filter_expires_before = params.filter_expires_before;
        let filter_expires_after = params.filter_expires_after;
        let sort = params.sort;
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_status {
            local_req_builder =
                local_req_builder.query(&[("filter[status]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_id {
            for param in local {
                local_req_builder = local_req_builder.query(&[("filter[id]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_author_uuid {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[author_uuid]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_expires_before {
            local_req_builder = local_req_builder.query(&[(
                "filter[expires_before]",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local_query_param) = filter_expires_after {
            local_req_builder = local_req_builder.query(&[(
                "filter[expires_after]",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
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

    /// List the organization's skills: step-by-step guidance, also called playbooks, that Bits
    /// Security Analyst follows in the investigations their tags match.
    pub async fn list_security_agent_skills(
        &self,
        params: ListSecurityAgentSkillsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSkillListResponse,
        datadog::Error<ListSecurityAgentSkillsError>,
    > {
        match self.list_security_agent_skills_with_http_info(params).await {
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

    /// List the organization's skills: step-by-step guidance, also called playbooks, that Bits
    /// Security Analyst follows in the investigations their tags match.
    pub async fn list_security_agent_skills_with_http_info(
        &self,
        params: ListSecurityAgentSkillsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentSkillListResponse>,
        datadog::Error<ListSecurityAgentSkillsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_agent_skills";

        // unbox and build optional parameters
        let filter_status = params.filter_status;
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/skills",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_status {
            local_req_builder =
                local_req_builder.query(&[("filter[status]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentSkillListResponse>(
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
            let local_entity: Option<ListSecurityAgentSkillsError> =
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

    /// Replace the whole global knowledge document, shown as General Org Context in Datadog. To change part of it,
    /// get it first and send the full new text.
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

    /// Replace the whole global knowledge document, shown as General Org Context in Datadog. To change part of it,
    /// get it first and send the full new text.
    pub async fn update_security_agent_global_knowledge_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityAgentGlobalKnowledgeUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentGlobalKnowledgeResponse>,
        datadog::Error<UpdateSecurityAgentGlobalKnowledgeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_global_knowledge";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/global_knowledge",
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

    /// Set the Action Platform connection that Bits Security Analyst uses for an external tool. This replaces the tool's
    /// current connection, if it has one.
    ///
    /// If access to the connection is restricted, this also gives Bits Security Analyst the `resolver` relation in the
    /// connection's restriction policy. It removes that relation from the previous connection when no other tool uses it
    /// and you can edit that connection. If you manage the policy elsewhere, such as in Terraform, keep the `resolver`
    /// relation in it: without it, Bits Security Analyst cannot use the connection.
    ///
    /// An application key with scopes also needs `connections_read` and `connections_write`.
    pub async fn update_security_agent_integration_connection(
        &self,
        source: String,
        body: crate::datadogV2::model::SecurityAgentIntegrationConnectionUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentIntegrationConnectionResponse,
        datadog::Error<UpdateSecurityAgentIntegrationConnectionError>,
    > {
        match self
            .update_security_agent_integration_connection_with_http_info(source, body)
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

    /// Set the Action Platform connection that Bits Security Analyst uses for an external tool. This replaces the tool's
    /// current connection, if it has one.
    ///
    /// If access to the connection is restricted, this also gives Bits Security Analyst the `resolver` relation in the
    /// connection's restriction policy. It removes that relation from the previous connection when no other tool uses it
    /// and you can edit that connection. If you manage the policy elsewhere, such as in Terraform, keep the `resolver`
    /// relation in it: without it, Bits Security Analyst cannot use the connection.
    ///
    /// An application key with scopes also needs `connections_read` and `connections_write`.
    pub async fn update_security_agent_integration_connection_with_http_info(
        &self,
        source: String,
        body: crate::datadogV2::model::SecurityAgentIntegrationConnectionUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::SecurityAgentIntegrationConnectionResponse,
        >,
        datadog::Error<UpdateSecurityAgentIntegrationConnectionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_integration_connection";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/integration_connections/{source}",
            local_configuration.get_operation_host(local_operation_id),
            source = datadog::urlencode(source)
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
                crate::datadogV2::model::SecurityAgentIntegrationConnectionResponse,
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
            let local_entity: Option<UpdateSecurityAgentIntegrationConnectionError> =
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

    /// Replace a situational knowledge entry (a context entry, shown as Situational Context in Datadog). The request
    /// replaces the whole entry: send `content`, `status`, and the optional attributes to keep, and omit the ones
    /// that are unset or that you want to clear. The entry keeps its ID and gets a new version.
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

    /// Replace a situational knowledge entry (a context entry, shown as Situational Context in Datadog). The request
    /// replaces the whole entry: send `content`, `status`, and the optional attributes to keep, and omit the ones
    /// that are unset or that you want to clear. The entry keeps its ID and gets a new version.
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

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/situational_knowledge/{knowledge_id}",
            local_configuration.get_operation_host(local_operation_id),
            knowledge_id = datadog::urlencode(knowledge_id)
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

    /// Replace a skill (also called a playbook). The request replaces the whole skill: send `name`,
    /// `content`, `status`, and the tags to keep, and omit `tags` to clear them. The skill keeps its ID and gets
    /// a new version.
    pub async fn update_security_agent_skill(
        &self,
        knowledge_id: String,
        body: crate::datadogV2::model::SecurityAgentSkillUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityAgentSkillResponse,
        datadog::Error<UpdateSecurityAgentSkillError>,
    > {
        match self
            .update_security_agent_skill_with_http_info(knowledge_id, body)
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

    /// Replace a skill (also called a playbook). The request replaces the whole skill: send `name`,
    /// `content`, `status`, and the tags to keep, and omit `tags` to clear them. The skill keeps its ID and gets
    /// a new version.
    pub async fn update_security_agent_skill_with_http_info(
        &self,
        knowledge_id: String,
        body: crate::datadogV2::model::SecurityAgentSkillUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityAgentSkillResponse>,
        datadog::Error<UpdateSecurityAgentSkillError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_agent_skill";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/security_agent/skills/{knowledge_id}",
            local_configuration.get_operation_host(local_operation_id),
            knowledge_id = datadog::urlencode(knowledge_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityAgentSkillResponse>(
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
            let local_entity: Option<UpdateSecurityAgentSkillError> =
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
