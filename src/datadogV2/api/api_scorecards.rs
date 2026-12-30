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

/// GetScorecardCampaignOptionalParams is a struct for passing parameters to the method [`ScorecardsAPI::get_scorecard_campaign`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetScorecardCampaignOptionalParams {
    /// Set to `scores` to return the score of the campaign and of its rules in `included`. Other values return 400.
    pub include: Option<String>,
    /// Set to `true` to return the entity and rule counts of the campaign in its `meta`.
    pub include_meta: Option<bool>,
}

impl GetScorecardCampaignOptionalParams {
    /// Set to `scores` to return the score of the campaign and of its rules in `included`. Other values return 400.
    pub fn include(mut self, value: String) -> Self {
        self.include = Some(value);
        self
    }
    /// Set to `true` to return the entity and rule counts of the campaign in its `meta`.
    pub fn include_meta(mut self, value: bool) -> Self {
        self.include_meta = Some(value);
        self
    }
}

/// ListScorecardCampaignsOptionalParams is a struct for passing parameters to the method [`ScorecardsAPI::list_scorecard_campaigns`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListScorecardCampaignsOptionalParams {
    /// Maximum number of campaigns to return, up to 25. Larger values are lowered to 25.
    pub page_size: Option<i64>,
    /// Deprecated. Maximum number of campaigns to return. Use `page[size]` instead.
    pub page_limit: Option<i64>,
    /// Offset for pagination.
    pub page_offset: Option<i64>,
    /// Filter campaigns by name (full-text search).
    pub filter_campaign_name: Option<String>,
    /// Filter campaigns by status, as a comma-separated list of `not_started`, `in_progress`, and `completed`. Other values return 400.
    pub filter_campaign_status: Option<String>,
    /// Filter campaigns by owning team IDs, as a comma-separated list.
    pub filter_campaign_owner: Option<String>,
    /// Filter campaigns by IDs, as a comma-separated list of UUIDs. Other values return 400.
    pub filter_campaign_id: Option<String>,
    /// Return campaigns that contain one of these rules, as a comma-separated list of rule IDs.
    pub filter_rule_id: Option<String>,
    /// Return campaigns that contain a rule of one of these levels, as a comma-separated list. Values that are not numbers return 400.
    pub filter_rule_level: Option<String>,
    /// Return campaigns that contain a rule with this name.
    pub filter_rule_name: Option<String>,
    /// Return campaigns that contain a rule owned by one of these team handles, as a comma-separated list.
    pub filter_rule_owner: Option<String>,
    /// Return campaigns that contain a rule of one of these scorecards, as a comma-separated list of scorecard IDs.
    pub filter_rule_scorecard_id: Option<String>,
    /// Return campaigns that contain an enabled (`true`) or disabled (`false`) rule.
    pub filter_rule_enabled: Option<bool>,
    /// Return campaigns that contain a custom (`true`) or built-in (`false`) rule.
    pub filter_rule_custom: Option<bool>,
    /// Comma-separated list of fields to sort by: `name`, `key`, `urgency`, `due_date`, `status`, `priority`, `created_at`, or `modified_at`.
    /// Prefix a field with `-` to sort in descending order. Unknown fields are ignored.
    pub sort: Option<String>,
    /// Set to `scores` to return the score of each campaign and of its rules in `included`. Other values return 400.
    pub include: Option<String>,
    /// Set to `true` to return the entity and rule counts of each campaign in its `meta`.
    pub include_meta: Option<bool>,
}

impl ListScorecardCampaignsOptionalParams {
    /// Maximum number of campaigns to return, up to 25. Larger values are lowered to 25.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Deprecated. Maximum number of campaigns to return. Use `page[size]` instead.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Offset for pagination.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Filter campaigns by name (full-text search).
    pub fn filter_campaign_name(mut self, value: String) -> Self {
        self.filter_campaign_name = Some(value);
        self
    }
    /// Filter campaigns by status, as a comma-separated list of `not_started`, `in_progress`, and `completed`. Other values return 400.
    pub fn filter_campaign_status(mut self, value: String) -> Self {
        self.filter_campaign_status = Some(value);
        self
    }
    /// Filter campaigns by owning team IDs, as a comma-separated list.
    pub fn filter_campaign_owner(mut self, value: String) -> Self {
        self.filter_campaign_owner = Some(value);
        self
    }
    /// Filter campaigns by IDs, as a comma-separated list of UUIDs. Other values return 400.
    pub fn filter_campaign_id(mut self, value: String) -> Self {
        self.filter_campaign_id = Some(value);
        self
    }
    /// Return campaigns that contain one of these rules, as a comma-separated list of rule IDs.
    pub fn filter_rule_id(mut self, value: String) -> Self {
        self.filter_rule_id = Some(value);
        self
    }
    /// Return campaigns that contain a rule of one of these levels, as a comma-separated list. Values that are not numbers return 400.
    pub fn filter_rule_level(mut self, value: String) -> Self {
        self.filter_rule_level = Some(value);
        self
    }
    /// Return campaigns that contain a rule with this name.
    pub fn filter_rule_name(mut self, value: String) -> Self {
        self.filter_rule_name = Some(value);
        self
    }
    /// Return campaigns that contain a rule owned by one of these team handles, as a comma-separated list.
    pub fn filter_rule_owner(mut self, value: String) -> Self {
        self.filter_rule_owner = Some(value);
        self
    }
    /// Return campaigns that contain a rule of one of these scorecards, as a comma-separated list of scorecard IDs.
    pub fn filter_rule_scorecard_id(mut self, value: String) -> Self {
        self.filter_rule_scorecard_id = Some(value);
        self
    }
    /// Return campaigns that contain an enabled (`true`) or disabled (`false`) rule.
    pub fn filter_rule_enabled(mut self, value: bool) -> Self {
        self.filter_rule_enabled = Some(value);
        self
    }
    /// Return campaigns that contain a custom (`true`) or built-in (`false`) rule.
    pub fn filter_rule_custom(mut self, value: bool) -> Self {
        self.filter_rule_custom = Some(value);
        self
    }
    /// Comma-separated list of fields to sort by: `name`, `key`, `urgency`, `due_date`, `status`, `priority`, `created_at`, or `modified_at`.
    /// Prefix a field with `-` to sort in descending order. Unknown fields are ignored.
    pub fn sort(mut self, value: String) -> Self {
        self.sort = Some(value);
        self
    }
    /// Set to `scores` to return the score of each campaign and of its rules in `included`. Other values return 400.
    pub fn include(mut self, value: String) -> Self {
        self.include = Some(value);
        self
    }
    /// Set to `true` to return the entity and rule counts of each campaign in its `meta`.
    pub fn include_meta(mut self, value: bool) -> Self {
        self.include_meta = Some(value);
        self
    }
}

/// ListScorecardOutcomesOptionalParams is a struct for passing parameters to the method [`ScorecardsAPI::list_scorecard_outcomes`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListScorecardOutcomesOptionalParams {
    /// Number of outcomes to return, up to 1000.
    pub page_size: Option<i64>,
    /// Specific offset to use as the beginning of the returned page.
    pub page_offset: Option<i64>,
    /// Comma-separated list of related resources to return in `included`: `rule`, `entity`, `scorecard`, and `execution_state` (with `rule`, the latest evaluation and indexing of each rule). Unknown values are ignored.
    pub include: Option<String>,
    /// Comma-separated list of fields to sort by: `entity`, `entity.kind`, `entity.name`, `rule`, `rule.name`, `source`, `state`, `created_at`, `modified_at`, or `modified_by`.
    /// Prefix a field with `-` to sort in descending order. Unknown fields are ignored.
    pub sort: Option<String>,
    /// Deprecated. Return only specified values in the outcome attributes.
    pub fields_outcome: Option<String>,
    /// Return only specified values in the included rule details.
    pub fields_rule: Option<String>,
    /// Deprecated. Filter outcomes on a specific service name. Use `filter[entity][reference]=service:NAME` or `filter[entity][query]` instead.
    pub filter_outcome_service_name: Option<String>,
    /// Filter outcomes by state, as a comma-separated list of `pass`, `fail`, `skip`, and `n/a` (no data). Other values return 400.
    pub filter_outcome_state: Option<String>,
    /// Deprecated. Filter outcomes based on whether a rule is enabled or disabled. Use `filter[rule][is_enabled]` instead.
    pub filter_rule_enabled: Option<bool>,
    /// Filter outcomes on whether their rule is enabled (`true`) or disabled (`false`).
    pub filter_rule_is_enabled: Option<bool>,
    /// Filter outcomes on whether their rule is a custom rule (`true`) or a built-in rule (`false`).
    pub filter_rule_is_custom: Option<bool>,
    /// Filter outcomes on rule IDs, as a comma-separated list.
    pub filter_rule_id: Option<String>,
    /// Filter outcomes based on rule name.
    pub filter_rule_name: Option<String>,
    /// Filter outcomes on rule levels, as a comma-separated list.
    pub filter_rule_level: Option<String>,
    /// Filter outcomes on the team handles that own their rule, as a comma-separated list.
    pub filter_rule_owner: Option<String>,
    /// Filter outcomes on the scorecards of their rule, as a comma-separated list of scorecard IDs.
    pub filter_rule_scorecard_id: Option<String>,
    /// Filter outcomes on the campaigns that contain their entity and rule, as a comma-separated list of campaign IDs.
    pub filter_campaign_id: Option<String>,
    /// Filter outcomes on one entity, as an entity reference such as `service:my-service`. An invalid reference returns 400.
    pub filter_entity_reference: Option<String>,
    /// Filter outcomes with an entity query, such as `kind:service AND team:my-team`. An invalid query returns 400.
    pub filter_entity_query: Option<String>,
    /// Filter outcomes on entity tags, as a comma-separated list. An outcome matches when its entity has any of the tags.
    pub filter_entity_tags: Option<String>,
}

impl ListScorecardOutcomesOptionalParams {
    /// Number of outcomes to return, up to 1000.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Specific offset to use as the beginning of the returned page.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Comma-separated list of related resources to return in `included`: `rule`, `entity`, `scorecard`, and `execution_state` (with `rule`, the latest evaluation and indexing of each rule). Unknown values are ignored.
    pub fn include(mut self, value: String) -> Self {
        self.include = Some(value);
        self
    }
    /// Comma-separated list of fields to sort by: `entity`, `entity.kind`, `entity.name`, `rule`, `rule.name`, `source`, `state`, `created_at`, `modified_at`, or `modified_by`.
    /// Prefix a field with `-` to sort in descending order. Unknown fields are ignored.
    pub fn sort(mut self, value: String) -> Self {
        self.sort = Some(value);
        self
    }
    /// Deprecated. Return only specified values in the outcome attributes.
    pub fn fields_outcome(mut self, value: String) -> Self {
        self.fields_outcome = Some(value);
        self
    }
    /// Return only specified values in the included rule details.
    pub fn fields_rule(mut self, value: String) -> Self {
        self.fields_rule = Some(value);
        self
    }
    /// Deprecated. Filter outcomes on a specific service name. Use `filter[entity][reference]=service:NAME` or `filter[entity][query]` instead.
    pub fn filter_outcome_service_name(mut self, value: String) -> Self {
        self.filter_outcome_service_name = Some(value);
        self
    }
    /// Filter outcomes by state, as a comma-separated list of `pass`, `fail`, `skip`, and `n/a` (no data). Other values return 400.
    pub fn filter_outcome_state(mut self, value: String) -> Self {
        self.filter_outcome_state = Some(value);
        self
    }
    /// Deprecated. Filter outcomes based on whether a rule is enabled or disabled. Use `filter[rule][is_enabled]` instead.
    pub fn filter_rule_enabled(mut self, value: bool) -> Self {
        self.filter_rule_enabled = Some(value);
        self
    }
    /// Filter outcomes on whether their rule is enabled (`true`) or disabled (`false`).
    pub fn filter_rule_is_enabled(mut self, value: bool) -> Self {
        self.filter_rule_is_enabled = Some(value);
        self
    }
    /// Filter outcomes on whether their rule is a custom rule (`true`) or a built-in rule (`false`).
    pub fn filter_rule_is_custom(mut self, value: bool) -> Self {
        self.filter_rule_is_custom = Some(value);
        self
    }
    /// Filter outcomes on rule IDs, as a comma-separated list.
    pub fn filter_rule_id(mut self, value: String) -> Self {
        self.filter_rule_id = Some(value);
        self
    }
    /// Filter outcomes based on rule name.
    pub fn filter_rule_name(mut self, value: String) -> Self {
        self.filter_rule_name = Some(value);
        self
    }
    /// Filter outcomes on rule levels, as a comma-separated list.
    pub fn filter_rule_level(mut self, value: String) -> Self {
        self.filter_rule_level = Some(value);
        self
    }
    /// Filter outcomes on the team handles that own their rule, as a comma-separated list.
    pub fn filter_rule_owner(mut self, value: String) -> Self {
        self.filter_rule_owner = Some(value);
        self
    }
    /// Filter outcomes on the scorecards of their rule, as a comma-separated list of scorecard IDs.
    pub fn filter_rule_scorecard_id(mut self, value: String) -> Self {
        self.filter_rule_scorecard_id = Some(value);
        self
    }
    /// Filter outcomes on the campaigns that contain their entity and rule, as a comma-separated list of campaign IDs.
    pub fn filter_campaign_id(mut self, value: String) -> Self {
        self.filter_campaign_id = Some(value);
        self
    }
    /// Filter outcomes on one entity, as an entity reference such as `service:my-service`. An invalid reference returns 400.
    pub fn filter_entity_reference(mut self, value: String) -> Self {
        self.filter_entity_reference = Some(value);
        self
    }
    /// Filter outcomes with an entity query, such as `kind:service AND team:my-team`. An invalid query returns 400.
    pub fn filter_entity_query(mut self, value: String) -> Self {
        self.filter_entity_query = Some(value);
        self
    }
    /// Filter outcomes on entity tags, as a comma-separated list. An outcome matches when its entity has any of the tags.
    pub fn filter_entity_tags(mut self, value: String) -> Self {
        self.filter_entity_tags = Some(value);
        self
    }
}

/// ListScorecardRulesOptionalParams is a struct for passing parameters to the method [`ScorecardsAPI::list_scorecard_rules`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListScorecardRulesOptionalParams {
    /// Number of items to return per page. The maximum allowed value is 100.
    pub page_size: Option<i64>,
    /// Specific offset to use as the beginning of the returned page.
    pub page_offset: Option<i64>,
    /// Comma-separated list of related resources to return in `included`. Unknown values are ignored.
    /// - `scorecard`: the scorecard of each rule.
    /// - `policy_scope`: the entities each rule applies to.
    /// - `policy_scope_diagnostics`: the parts of a legacy `scope_query` that the policy scope cannot express.
    /// - `scope`: the legacy scope of each rule. Use `policy_scope` instead.
    /// - `template`: the default DDSQL query of built-in rules.
    /// - `execution_state`: the latest evaluation and indexing of each rule, to know when its outcomes are up to date.
    pub include: Option<String>,
    /// Filter the rules on rule IDs, as a comma-separated list.
    pub filter_rule_id: Option<String>,
    /// Filter for enabled rules only.
    pub filter_rule_enabled: Option<bool>,
    /// Filter for custom rules only.
    pub filter_rule_custom: Option<bool>,
    /// Filter rules on the rule name.
    pub filter_rule_name: Option<String>,
    /// Filter rules on the rule description.
    pub filter_rule_description: Option<String>,
    /// Return only specific fields in the response for rule attributes.
    pub fields_rule: Option<String>,
    /// Return only specific fields in the included response for scorecard attributes.
    pub fields_scorecard: Option<String>,
}

impl ListScorecardRulesOptionalParams {
    /// Number of items to return per page. The maximum allowed value is 100.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Specific offset to use as the beginning of the returned page.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Comma-separated list of related resources to return in `included`. Unknown values are ignored.
    /// - `scorecard`: the scorecard of each rule.
    /// - `policy_scope`: the entities each rule applies to.
    /// - `policy_scope_diagnostics`: the parts of a legacy `scope_query` that the policy scope cannot express.
    /// - `scope`: the legacy scope of each rule. Use `policy_scope` instead.
    /// - `template`: the default DDSQL query of built-in rules.
    /// - `execution_state`: the latest evaluation and indexing of each rule, to know when its outcomes are up to date.
    pub fn include(mut self, value: String) -> Self {
        self.include = Some(value);
        self
    }
    /// Filter the rules on rule IDs, as a comma-separated list.
    pub fn filter_rule_id(mut self, value: String) -> Self {
        self.filter_rule_id = Some(value);
        self
    }
    /// Filter for enabled rules only.
    pub fn filter_rule_enabled(mut self, value: bool) -> Self {
        self.filter_rule_enabled = Some(value);
        self
    }
    /// Filter for custom rules only.
    pub fn filter_rule_custom(mut self, value: bool) -> Self {
        self.filter_rule_custom = Some(value);
        self
    }
    /// Filter rules on the rule name.
    pub fn filter_rule_name(mut self, value: String) -> Self {
        self.filter_rule_name = Some(value);
        self
    }
    /// Filter rules on the rule description.
    pub fn filter_rule_description(mut self, value: String) -> Self {
        self.filter_rule_description = Some(value);
        self
    }
    /// Return only specific fields in the response for rule attributes.
    pub fn fields_rule(mut self, value: String) -> Self {
        self.fields_rule = Some(value);
        self
    }
    /// Return only specific fields in the included response for scorecard attributes.
    pub fn fields_scorecard(mut self, value: String) -> Self {
        self.fields_scorecard = Some(value);
        self
    }
}

/// ListScorecardScoresOptionalParams is a struct for passing parameters to the method [`ScorecardsAPI::list_scorecard_scores`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListScorecardScoresOptionalParams {
    /// Filter scores by rule ID(s), comma-separated.
    pub filter_rule_id: Option<String>,
    /// Filter scores by rule name.
    pub filter_rule_name: Option<String>,
    /// Filter scores by rule level(s), comma-separated.
    pub filter_rule_level: Option<String>,
    /// Filter scores by scorecard ID(s), comma-separated.
    pub filter_rule_scorecard_id: Option<String>,
    /// Filter scores to show only custom rules.
    pub filter_rule_is_custom: Option<bool>,
    /// Filter scores to show only enabled rules.
    pub filter_rule_is_enabled: Option<bool>,
    /// Filter scores by the team handles that own the rules, comma-separated.
    pub filter_rule_owner: Option<String>,
    /// Filter scores to the entities and rules of these campaigns, as a comma-separated list of campaign IDs.
    pub filter_campaign_id: Option<String>,
    /// Filter scores to one entity, as an entity reference such as `service:my-service`. An invalid reference returns 400.
    pub filter_entity_reference: Option<String>,
    /// Filter scores with an entity query, such as `kind:service AND team:my-team`. Use it for entity tags, facets, negations, and wildcards. An invalid query returns 400.
    pub filter_entity_query: Option<String>,
    /// Filter scores on entity tags, as a comma-separated list. An entity matches when it has any of the tags.
    pub filter_entity_tags: Option<String>,
    /// Sparse fieldset for scores: return only these score attributes. `level` (with `by-entity`) adds the rule level, and `total_entities` (with `by-team`) adds the number of entities. Requesting both returns 400.
    pub fields_score: Option<String>,
    /// Comma-separated list of fields to sort by: `score`, `id`, `count` (the denominator), `total_fail`, or `entity_name` (with `by-entity` only).
    /// Prefix a field with `-` to sort in descending order. Other fields are ignored.
    pub sort: Option<String>,
    /// Offset for pagination.
    pub page_offset: Option<i64>,
    /// Number of scores to return, up to 10,000. Larger values are lowered to 10,000.
    pub page_size: Option<i64>,
    /// Deprecated. Number of scores to return, up to 10,000. Use `page[size]` instead.
    pub page_limit: Option<i64>,
}

impl ListScorecardScoresOptionalParams {
    /// Filter scores by rule ID(s), comma-separated.
    pub fn filter_rule_id(mut self, value: String) -> Self {
        self.filter_rule_id = Some(value);
        self
    }
    /// Filter scores by rule name.
    pub fn filter_rule_name(mut self, value: String) -> Self {
        self.filter_rule_name = Some(value);
        self
    }
    /// Filter scores by rule level(s), comma-separated.
    pub fn filter_rule_level(mut self, value: String) -> Self {
        self.filter_rule_level = Some(value);
        self
    }
    /// Filter scores by scorecard ID(s), comma-separated.
    pub fn filter_rule_scorecard_id(mut self, value: String) -> Self {
        self.filter_rule_scorecard_id = Some(value);
        self
    }
    /// Filter scores to show only custom rules.
    pub fn filter_rule_is_custom(mut self, value: bool) -> Self {
        self.filter_rule_is_custom = Some(value);
        self
    }
    /// Filter scores to show only enabled rules.
    pub fn filter_rule_is_enabled(mut self, value: bool) -> Self {
        self.filter_rule_is_enabled = Some(value);
        self
    }
    /// Filter scores by the team handles that own the rules, comma-separated.
    pub fn filter_rule_owner(mut self, value: String) -> Self {
        self.filter_rule_owner = Some(value);
        self
    }
    /// Filter scores to the entities and rules of these campaigns, as a comma-separated list of campaign IDs.
    pub fn filter_campaign_id(mut self, value: String) -> Self {
        self.filter_campaign_id = Some(value);
        self
    }
    /// Filter scores to one entity, as an entity reference such as `service:my-service`. An invalid reference returns 400.
    pub fn filter_entity_reference(mut self, value: String) -> Self {
        self.filter_entity_reference = Some(value);
        self
    }
    /// Filter scores with an entity query, such as `kind:service AND team:my-team`. Use it for entity tags, facets, negations, and wildcards. An invalid query returns 400.
    pub fn filter_entity_query(mut self, value: String) -> Self {
        self.filter_entity_query = Some(value);
        self
    }
    /// Filter scores on entity tags, as a comma-separated list. An entity matches when it has any of the tags.
    pub fn filter_entity_tags(mut self, value: String) -> Self {
        self.filter_entity_tags = Some(value);
        self
    }
    /// Sparse fieldset for scores: return only these score attributes. `level` (with `by-entity`) adds the rule level, and `total_entities` (with `by-team`) adds the number of entities. Requesting both returns 400.
    pub fn fields_score(mut self, value: String) -> Self {
        self.fields_score = Some(value);
        self
    }
    /// Comma-separated list of fields to sort by: `score`, `id`, `count` (the denominator), `total_fail`, or `entity_name` (with `by-entity` only).
    /// Prefix a field with `-` to sort in descending order. Other fields are ignored.
    pub fn sort(mut self, value: String) -> Self {
        self.sort = Some(value);
        self
    }
    /// Offset for pagination.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Number of scores to return, up to 10,000. Larger values are lowered to 10,000.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Deprecated. Number of scores to return, up to 10,000. Use `page[size]` instead.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListScorecardsOptionalParams is a struct for passing parameters to the method [`ScorecardsAPI::list_scorecards`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListScorecardsOptionalParams {
    /// Offset for pagination.
    pub page_offset: Option<i64>,
    /// Maximum number of scorecards to return.
    pub page_size: Option<i64>,
    /// Filter by scorecard ID.
    pub filter_scorecard_id: Option<String>,
    /// Filter by scorecard name (partial match).
    pub filter_scorecard_name: Option<String>,
    /// Filter by scorecard description (partial match).
    pub filter_scorecard_description: Option<String>,
}

impl ListScorecardsOptionalParams {
    /// Offset for pagination.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of scorecards to return.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Filter by scorecard ID.
    pub fn filter_scorecard_id(mut self, value: String) -> Self {
        self.filter_scorecard_id = Some(value);
        self
    }
    /// Filter by scorecard name (partial match).
    pub fn filter_scorecard_name(mut self, value: String) -> Self {
        self.filter_scorecard_name = Some(value);
        self
    }
    /// Filter by scorecard description (partial match).
    pub fn filter_scorecard_description(mut self, value: String) -> Self {
        self.filter_scorecard_description = Some(value);
        self
    }
}

/// CreateScorecardCampaignError is a struct for typed errors of method [`ScorecardsAPI::create_scorecard_campaign`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateScorecardCampaignError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateScorecardOutcomesBatchError is a struct for typed errors of method [`ScorecardsAPI::create_scorecard_outcomes_batch`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateScorecardOutcomesBatchError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateScorecardRuleError is a struct for typed errors of method [`ScorecardsAPI::create_scorecard_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateScorecardRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteScorecardCampaignError is a struct for typed errors of method [`ScorecardsAPI::delete_scorecard_campaign`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteScorecardCampaignError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteScorecardRuleError is a struct for typed errors of method [`ScorecardsAPI::delete_scorecard_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteScorecardRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetScorecardCampaignError is a struct for typed errors of method [`ScorecardsAPI::get_scorecard_campaign`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetScorecardCampaignError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// LinkWorkflowToScorecardRuleError is a struct for typed errors of method [`ScorecardsAPI::link_workflow_to_scorecard_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LinkWorkflowToScorecardRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListScorecardCampaignsError is a struct for typed errors of method [`ScorecardsAPI::list_scorecard_campaigns`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListScorecardCampaignsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListScorecardOutcomesError is a struct for typed errors of method [`ScorecardsAPI::list_scorecard_outcomes`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListScorecardOutcomesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListScorecardRulesError is a struct for typed errors of method [`ScorecardsAPI::list_scorecard_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListScorecardRulesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListScorecardScoresError is a struct for typed errors of method [`ScorecardsAPI::list_scorecard_scores`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListScorecardScoresError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListScorecardsError is a struct for typed errors of method [`ScorecardsAPI::list_scorecards`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListScorecardsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UnlinkWorkflowFromScorecardRuleError is a struct for typed errors of method [`ScorecardsAPI::unlink_workflow_from_scorecard_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UnlinkWorkflowFromScorecardRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateScorecardCampaignError is a struct for typed errors of method [`ScorecardsAPI::update_scorecard_campaign`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateScorecardCampaignError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateScorecardOutcomesError is a struct for typed errors of method [`ScorecardsAPI::update_scorecard_outcomes`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateScorecardOutcomesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateScorecardRuleError is a struct for typed errors of method [`ScorecardsAPI::update_scorecard_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateScorecardRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// API to create and update scorecard rules and outcomes. See [Scorecards](<https://docs.datadoghq.com/service_catalog/scorecards>) for more information.
#[derive(Debug, Clone)]
pub struct ScorecardsAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for ScorecardsAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl ScorecardsAPI {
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

    /// Creates a new scorecard campaign. A key already used in the organization returns 409.
    /// The response includes the campaign's `policy_scope` in `included` when the campaign has a scope.
    pub async fn create_scorecard_campaign(
        &self,
        body: crate::datadogV2::model::CreateCampaignRequest,
    ) -> Result<
        crate::datadogV2::model::CampaignResponse,
        datadog::Error<CreateScorecardCampaignError>,
    > {
        match self.create_scorecard_campaign_with_http_info(body).await {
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

    /// Creates a new scorecard campaign. A key already used in the organization returns 409.
    /// The response includes the campaign's `policy_scope` in `included` when the campaign has a scope.
    pub async fn create_scorecard_campaign_with_http_info(
        &self,
        body: crate::datadogV2::model::CreateCampaignRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CampaignResponse>,
        datadog::Error<CreateScorecardCampaignError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_scorecard_campaign";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/campaigns",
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
            match serde_json::from_str::<crate::datadogV2::model::CampaignResponse>(&local_content)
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
            let local_entity: Option<CreateScorecardCampaignError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Sets multiple service-rule outcomes in a single batched request.
    pub async fn create_scorecard_outcomes_batch(
        &self,
        body: crate::datadogV2::model::OutcomesBatchRequest,
    ) -> Result<
        crate::datadogV2::model::OutcomesBatchResponse,
        datadog::Error<CreateScorecardOutcomesBatchError>,
    > {
        match self
            .create_scorecard_outcomes_batch_with_http_info(body)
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

    /// Sets multiple service-rule outcomes in a single batched request.
    pub async fn create_scorecard_outcomes_batch_with_http_info(
        &self,
        body: crate::datadogV2::model::OutcomesBatchRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::OutcomesBatchResponse>,
        datadog::Error<CreateScorecardOutcomesBatchError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_scorecard_outcomes_batch";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_scorecard_outcomes_batch' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/outcomes/batch",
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
            match serde_json::from_str::<crate::datadogV2::model::OutcomesBatchResponse>(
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
            let local_entity: Option<CreateScorecardOutcomesBatchError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Creates a new rule. `enabled` defaults to `true` and `level` defaults to `3`.
    /// To create a rule evaluated by Datadog, send `policy_type: ddsql` with a DDSQL query in `policy_definition`; Datadog runs the query before saving the rule.
    /// To create a manual rule, omit both and post its outcomes with the outcomes API, or link a workflow that posts them.
    /// A rule name already used in the organization, an unknown `scorecard_id`, or an invalid DDSQL query returns 400. For an invalid query, the `code` field of the error in the raw response body is the reason, such as `invalid_syntax` or `missing_columns`.
    pub async fn create_scorecard_rule(
        &self,
        body: crate::datadogV2::model::CreateRuleRequest,
    ) -> Result<crate::datadogV2::model::CreateRuleResponse, datadog::Error<CreateScorecardRuleError>>
    {
        match self.create_scorecard_rule_with_http_info(body).await {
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

    /// Creates a new rule. `enabled` defaults to `true` and `level` defaults to `3`.
    /// To create a rule evaluated by Datadog, send `policy_type: ddsql` with a DDSQL query in `policy_definition`; Datadog runs the query before saving the rule.
    /// To create a manual rule, omit both and post its outcomes with the outcomes API, or link a workflow that posts them.
    /// A rule name already used in the organization, an unknown `scorecard_id`, or an invalid DDSQL query returns 400. For an invalid query, the `code` field of the error in the raw response body is the reason, such as `invalid_syntax` or `missing_columns`.
    pub async fn create_scorecard_rule_with_http_info(
        &self,
        body: crate::datadogV2::model::CreateRuleRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CreateRuleResponse>,
        datadog::Error<CreateScorecardRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_scorecard_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/rules",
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
            match serde_json::from_str::<crate::datadogV2::model::CreateRuleResponse>(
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
            let local_entity: Option<CreateScorecardRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes a single campaign by ID or key. A `campaign_id` that is a UUID is read as the campaign ID; any other value is read as the campaign key.
    pub async fn delete_scorecard_campaign(
        &self,
        campaign_id: String,
    ) -> Result<(), datadog::Error<DeleteScorecardCampaignError>> {
        match self
            .delete_scorecard_campaign_with_http_info(campaign_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Deletes a single campaign by ID or key. A `campaign_id` that is a UUID is read as the campaign ID; any other value is read as the campaign key.
    pub async fn delete_scorecard_campaign_with_http_info(
        &self,
        campaign_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteScorecardCampaignError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_scorecard_campaign";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/campaigns/{campaign_id}",
            local_configuration.get_operation_host(local_operation_id),
            campaign_id = datadog::urlencode(campaign_id)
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
            let local_entity: Option<DeleteScorecardCampaignError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes a single rule. When it is the last rule of its scorecard, the scorecard is deleted too, and the response is 200 with the deleted rule in `data`.
    /// Otherwise, the response is 204 with no body.
    pub async fn delete_scorecard_rule(
        &self,
        rule_id: String,
    ) -> Result<(), datadog::Error<DeleteScorecardRuleError>> {
        match self.delete_scorecard_rule_with_http_info(rule_id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Deletes a single rule. When it is the last rule of its scorecard, the scorecard is deleted too, and the response is 200 with the deleted rule in `data`.
    /// Otherwise, the response is 204 with no body.
    pub async fn delete_scorecard_rule_with_http_info(
        &self,
        rule_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteScorecardRuleError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_scorecard_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/rules/{rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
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
            let local_entity: Option<DeleteScorecardRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Fetches a single campaign by ID or key. A `campaign_id` that is a UUID is read as the campaign ID; any other value is read as the campaign key.
    pub async fn get_scorecard_campaign(
        &self,
        campaign_id: String,
        params: GetScorecardCampaignOptionalParams,
    ) -> Result<crate::datadogV2::model::CampaignResponse, datadog::Error<GetScorecardCampaignError>>
    {
        match self
            .get_scorecard_campaign_with_http_info(campaign_id, params)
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

    /// Fetches a single campaign by ID or key. A `campaign_id` that is a UUID is read as the campaign ID; any other value is read as the campaign key.
    pub async fn get_scorecard_campaign_with_http_info(
        &self,
        campaign_id: String,
        params: GetScorecardCampaignOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CampaignResponse>,
        datadog::Error<GetScorecardCampaignError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_scorecard_campaign";

        // unbox and build optional parameters
        let include = params.include;
        let include_meta = params.include_meta;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/campaigns/{campaign_id}",
            local_configuration.get_operation_host(local_operation_id),
            campaign_id = datadog::urlencode(campaign_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = include {
            local_req_builder =
                local_req_builder.query(&[("include", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_meta {
            local_req_builder =
                local_req_builder.query(&[("include_meta", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::CampaignResponse>(&local_content)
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
            let local_entity: Option<GetScorecardCampaignError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Links a workflow to a rule, replacing any workflow already linked. Linking does not run the workflow: the workflow runs on its own trigger, such as a schedule, and posts the rule's outcomes with the outcomes API.
    /// The link lets the Scorecards UI show the workflow and its runs on the rule. Datadog checks only that `workflow_id` is a UUID, not that the workflow exists.
    pub async fn link_workflow_to_scorecard_rule(
        &self,
        rule_id: String,
        workflow_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<LinkWorkflowToScorecardRuleError>> {
        match self
            .link_workflow_to_scorecard_rule_with_http_info(rule_id, workflow_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Links a workflow to a rule, replacing any workflow already linked. Linking does not run the workflow: the workflow runs on its own trigger, such as a schedule, and posts the rule's outcomes with the outcomes API.
    /// The link lets the Scorecards UI show the workflow and its runs on the rule. Datadog checks only that `workflow_id` is a UUID, not that the workflow exists.
    pub async fn link_workflow_to_scorecard_rule_with_http_info(
        &self,
        rule_id: String,
        workflow_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<LinkWorkflowToScorecardRuleError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.link_workflow_to_scorecard_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.link_workflow_to_scorecard_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/rules/{rule_id}/workflow/{workflow_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id),
            workflow_id = datadog::urlencode(workflow_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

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
            let local_entity: Option<LinkWorkflowToScorecardRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Fetches all scorecard campaigns. Filters on campaign attributes and on rules combine: a campaign is returned when it matches the campaign filters and contains at least one rule that matches the rule filters.
    pub async fn list_scorecard_campaigns(
        &self,
        params: ListScorecardCampaignsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListCampaignsResponse,
        datadog::Error<ListScorecardCampaignsError>,
    > {
        match self.list_scorecard_campaigns_with_http_info(params).await {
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

    /// Fetches all scorecard campaigns. Filters on campaign attributes and on rules combine: a campaign is returned when it matches the campaign filters and contains at least one rule that matches the rule filters.
    pub async fn list_scorecard_campaigns_with_http_info(
        &self,
        params: ListScorecardCampaignsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListCampaignsResponse>,
        datadog::Error<ListScorecardCampaignsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_scorecard_campaigns";

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_limit = params.page_limit;
        let page_offset = params.page_offset;
        let filter_campaign_name = params.filter_campaign_name;
        let filter_campaign_status = params.filter_campaign_status;
        let filter_campaign_owner = params.filter_campaign_owner;
        let filter_campaign_id = params.filter_campaign_id;
        let filter_rule_id = params.filter_rule_id;
        let filter_rule_level = params.filter_rule_level;
        let filter_rule_name = params.filter_rule_name;
        let filter_rule_owner = params.filter_rule_owner;
        let filter_rule_scorecard_id = params.filter_rule_scorecard_id;
        let filter_rule_enabled = params.filter_rule_enabled;
        let filter_rule_custom = params.filter_rule_custom;
        let sort = params.sort;
        let include = params.include;
        let include_meta = params.include_meta;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/campaigns",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_campaign_name {
            local_req_builder = local_req_builder
                .query(&[("filter[campaign][name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_campaign_status {
            local_req_builder = local_req_builder
                .query(&[("filter[campaign][status]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_campaign_owner {
            local_req_builder = local_req_builder
                .query(&[("filter[campaign][owner]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_campaign_id {
            local_req_builder = local_req_builder
                .query(&[("filter[campaign][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_id {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_level {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][level]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_name {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_owner {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][owner]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_scorecard_id {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][scorecard_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_enabled {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][enabled]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_custom {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][custom]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include {
            local_req_builder =
                local_req_builder.query(&[("include", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include_meta {
            local_req_builder =
                local_req_builder.query(&[("include_meta", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ListCampaignsResponse>(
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
            let local_entity: Option<ListScorecardCampaignsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Fetches rule outcomes. The request must have at least one of these filters, or it returns 400: `filter[rule][id]`, `filter[rule][scorecard_id]`, `filter[rule][name]`, `filter[rule][level]`, `filter[rule][owner]`, `filter[rule][is_enabled]`, `filter[rule][is_custom]`, `filter[campaign][id]`, `filter[entity][tags]`, `filter[entity][query]`, `filter[entity][reference]`, or the deprecated `filter[outcome][service_name]`.
    /// To list the outcomes of every enabled rule, add `filter[rule][is_enabled]=true`.
    /// Outcomes written through the API show up after asynchronous processing, usually within a few minutes.
    pub async fn list_scorecard_outcomes(
        &self,
        params: ListScorecardOutcomesOptionalParams,
    ) -> Result<crate::datadogV2::model::OutcomesResponse, datadog::Error<ListScorecardOutcomesError>>
    {
        match self.list_scorecard_outcomes_with_http_info(params).await {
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

    pub fn list_scorecard_outcomes_with_pagination(
        &self,
        mut params: ListScorecardOutcomesOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::OutcomesResponseDataItem,
            datadog::Error<ListScorecardOutcomesError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i64 = 1000;
            if params.page_size.is_none() {
                params.page_size = Some(page_size);
            } else {
                page_size = params.page_size.unwrap().clone();
            }
            loop {
                let resp = self.list_scorecard_outcomes(params.clone()).await?;
                let Some(data) = resp.data else { break };

                let r = data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count < page_size as usize {
                    break;
                }
                if params.page_offset.is_none() {
                    params.page_offset = Some(page_size.clone());
                } else {
                    params.page_offset = Some(params.page_offset.unwrap() + page_size.clone());
                }
            }
        }
    }

    /// Fetches rule outcomes. The request must have at least one of these filters, or it returns 400: `filter[rule][id]`, `filter[rule][scorecard_id]`, `filter[rule][name]`, `filter[rule][level]`, `filter[rule][owner]`, `filter[rule][is_enabled]`, `filter[rule][is_custom]`, `filter[campaign][id]`, `filter[entity][tags]`, `filter[entity][query]`, `filter[entity][reference]`, or the deprecated `filter[outcome][service_name]`.
    /// To list the outcomes of every enabled rule, add `filter[rule][is_enabled]=true`.
    /// Outcomes written through the API show up after asynchronous processing, usually within a few minutes.
    pub async fn list_scorecard_outcomes_with_http_info(
        &self,
        params: ListScorecardOutcomesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::OutcomesResponse>,
        datadog::Error<ListScorecardOutcomesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_scorecard_outcomes";

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_offset = params.page_offset;
        let include = params.include;
        let sort = params.sort;
        let fields_outcome = params.fields_outcome;
        let fields_rule = params.fields_rule;
        let filter_outcome_service_name = params.filter_outcome_service_name;
        let filter_outcome_state = params.filter_outcome_state;
        let filter_rule_enabled = params.filter_rule_enabled;
        let filter_rule_is_enabled = params.filter_rule_is_enabled;
        let filter_rule_is_custom = params.filter_rule_is_custom;
        let filter_rule_id = params.filter_rule_id;
        let filter_rule_name = params.filter_rule_name;
        let filter_rule_level = params.filter_rule_level;
        let filter_rule_owner = params.filter_rule_owner;
        let filter_rule_scorecard_id = params.filter_rule_scorecard_id;
        let filter_campaign_id = params.filter_campaign_id;
        let filter_entity_reference = params.filter_entity_reference;
        let filter_entity_query = params.filter_entity_query;
        let filter_entity_tags = params.filter_entity_tags;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/outcomes",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include {
            local_req_builder =
                local_req_builder.query(&[("include", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = fields_outcome {
            local_req_builder =
                local_req_builder.query(&[("fields[outcome]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = fields_rule {
            local_req_builder =
                local_req_builder.query(&[("fields[rule]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_outcome_service_name {
            local_req_builder = local_req_builder.query(&[(
                "filter[outcome][service_name]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_outcome_state {
            local_req_builder = local_req_builder
                .query(&[("filter[outcome][state]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_enabled {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][enabled]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_is_enabled {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][is_enabled]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_is_custom {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][is_custom]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_id {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_name {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_level {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][level]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_owner {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][owner]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_scorecard_id {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][scorecard_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_campaign_id {
            local_req_builder = local_req_builder
                .query(&[("filter[campaign][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity_reference {
            local_req_builder = local_req_builder
                .query(&[("filter[entity][reference]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity_query {
            local_req_builder = local_req_builder
                .query(&[("filter[entity][query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity_tags {
            local_req_builder = local_req_builder
                .query(&[("filter[entity][tags]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::OutcomesResponse>(&local_content)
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
            let local_entity: Option<ListScorecardOutcomesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Fetch all rules.
    pub async fn list_scorecard_rules(
        &self,
        params: ListScorecardRulesOptionalParams,
    ) -> Result<crate::datadogV2::model::ListRulesResponse, datadog::Error<ListScorecardRulesError>>
    {
        match self.list_scorecard_rules_with_http_info(params).await {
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

    pub fn list_scorecard_rules_with_pagination(
        &self,
        mut params: ListScorecardRulesOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::ListRulesResponseDataItem,
            datadog::Error<ListScorecardRulesError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i64 = 10;
            if params.page_size.is_none() {
                params.page_size = Some(page_size);
            } else {
                page_size = params.page_size.unwrap().clone();
            }
            loop {
                let resp = self.list_scorecard_rules(params.clone()).await?;
                let Some(data) = resp.data else { break };

                let r = data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count < page_size as usize {
                    break;
                }
                if params.page_offset.is_none() {
                    params.page_offset = Some(page_size.clone());
                } else {
                    params.page_offset = Some(params.page_offset.unwrap() + page_size.clone());
                }
            }
        }
    }

    /// Fetch all rules.
    pub async fn list_scorecard_rules_with_http_info(
        &self,
        params: ListScorecardRulesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListRulesResponse>,
        datadog::Error<ListScorecardRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_scorecard_rules";

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_offset = params.page_offset;
        let include = params.include;
        let filter_rule_id = params.filter_rule_id;
        let filter_rule_enabled = params.filter_rule_enabled;
        let filter_rule_custom = params.filter_rule_custom;
        let filter_rule_name = params.filter_rule_name;
        let filter_rule_description = params.filter_rule_description;
        let fields_rule = params.fields_rule;
        let fields_scorecard = params.fields_scorecard;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = include {
            local_req_builder =
                local_req_builder.query(&[("include", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_id {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_enabled {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][enabled]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_custom {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][custom]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_name {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_description {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][description]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = fields_rule {
            local_req_builder =
                local_req_builder.query(&[("fields[rule]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = fields_scorecard {
            local_req_builder =
                local_req_builder.query(&[("fields[scorecard]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ListRulesResponse>(&local_content)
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
            let local_entity: Option<ListScorecardRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a list of scorecard scores for each aggregation type, with score breakdowns.
    pub async fn list_scorecard_scores(
        &self,
        aggregation: crate::datadogV2::model::ScorecardScoresAggregation,
        params: ListScorecardScoresOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListScorecardScoresResponse,
        datadog::Error<ListScorecardScoresError>,
    > {
        match self
            .list_scorecard_scores_with_http_info(aggregation, params)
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

    /// Returns a list of scorecard scores for each aggregation type, with score breakdowns.
    pub async fn list_scorecard_scores_with_http_info(
        &self,
        aggregation: crate::datadogV2::model::ScorecardScoresAggregation,
        params: ListScorecardScoresOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListScorecardScoresResponse>,
        datadog::Error<ListScorecardScoresError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_scorecard_scores";

        // unbox and build optional parameters
        let filter_rule_id = params.filter_rule_id;
        let filter_rule_name = params.filter_rule_name;
        let filter_rule_level = params.filter_rule_level;
        let filter_rule_scorecard_id = params.filter_rule_scorecard_id;
        let filter_rule_is_custom = params.filter_rule_is_custom;
        let filter_rule_is_enabled = params.filter_rule_is_enabled;
        let filter_rule_owner = params.filter_rule_owner;
        let filter_campaign_id = params.filter_campaign_id;
        let filter_entity_reference = params.filter_entity_reference;
        let filter_entity_query = params.filter_entity_query;
        let filter_entity_tags = params.filter_entity_tags;
        let fields_score = params.fields_score;
        let sort = params.sort;
        let page_offset = params.page_offset;
        let page_size = params.page_size;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/scores/{aggregation}",
            local_configuration.get_operation_host(local_operation_id),
            aggregation = datadog::urlencode(aggregation.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_rule_id {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_name {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_level {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][level]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_scorecard_id {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][scorecard_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_is_custom {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][is_custom]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_is_enabled {
            local_req_builder = local_req_builder
                .query(&[("filter[rule][is_enabled]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_owner {
            local_req_builder =
                local_req_builder.query(&[("filter[rule][owner]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_campaign_id {
            local_req_builder = local_req_builder
                .query(&[("filter[campaign][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity_reference {
            local_req_builder = local_req_builder
                .query(&[("filter[entity][reference]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity_query {
            local_req_builder = local_req_builder
                .query(&[("filter[entity][query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_entity_tags {
            local_req_builder = local_req_builder
                .query(&[("filter[entity][tags]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = fields_score {
            local_req_builder =
                local_req_builder.query(&[("fields[score]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ListScorecardScoresResponse>(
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
            let local_entity: Option<ListScorecardScoresError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Fetches all scorecards.
    pub async fn list_scorecards(
        &self,
        params: ListScorecardsOptionalParams,
    ) -> Result<crate::datadogV2::model::ListScorecardsResponse, datadog::Error<ListScorecardsError>>
    {
        match self.list_scorecards_with_http_info(params).await {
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

    /// Fetches all scorecards.
    pub async fn list_scorecards_with_http_info(
        &self,
        params: ListScorecardsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListScorecardsResponse>,
        datadog::Error<ListScorecardsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_scorecards";

        // unbox and build optional parameters
        let page_offset = params.page_offset;
        let page_size = params.page_size;
        let filter_scorecard_id = params.filter_scorecard_id;
        let filter_scorecard_name = params.filter_scorecard_name;
        let filter_scorecard_description = params.filter_scorecard_description;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/scorecards",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_scorecard_id {
            local_req_builder = local_req_builder
                .query(&[("filter[scorecard][id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_scorecard_name {
            local_req_builder = local_req_builder
                .query(&[("filter[scorecard][name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_scorecard_description {
            local_req_builder = local_req_builder.query(&[(
                "filter[scorecard][description]",
                &local_query_param.to_string(),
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
            match serde_json::from_str::<crate::datadogV2::model::ListScorecardsResponse>(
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
            let local_entity: Option<ListScorecardsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Removes the link between a rule and its workflow. The workflow itself is not changed and keeps running on its own trigger.
    /// Returns 204 also when no workflow is linked.
    pub async fn unlink_workflow_from_scorecard_rule(
        &self,
        rule_id: String,
    ) -> Result<(), datadog::Error<UnlinkWorkflowFromScorecardRuleError>> {
        match self
            .unlink_workflow_from_scorecard_rule_with_http_info(rule_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Removes the link between a rule and its workflow. The workflow itself is not changed and keeps running on its own trigger.
    /// Returns 204 also when no workflow is linked.
    pub async fn unlink_workflow_from_scorecard_rule_with_http_info(
        &self,
        rule_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<UnlinkWorkflowFromScorecardRuleError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.unlink_workflow_from_scorecard_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.unlink_workflow_from_scorecard_rule' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/rules/{rule_id}/workflow",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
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
            let local_entity: Option<UnlinkWorkflowFromScorecardRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates an existing campaign, selected by ID or key: a `campaign_id` that is a UUID is read as the campaign ID; any other value is read as the campaign key.
    /// The update replaces the campaign; see the request attributes for the fields that are required or cleared. The ID and the key of a campaign cannot be changed.
    pub async fn update_scorecard_campaign(
        &self,
        campaign_id: String,
        body: crate::datadogV2::model::UpdateCampaignRequest,
    ) -> Result<
        crate::datadogV2::model::CampaignResponse,
        datadog::Error<UpdateScorecardCampaignError>,
    > {
        match self
            .update_scorecard_campaign_with_http_info(campaign_id, body)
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

    /// Updates an existing campaign, selected by ID or key: a `campaign_id` that is a UUID is read as the campaign ID; any other value is read as the campaign key.
    /// The update replaces the campaign; see the request attributes for the fields that are required or cleared. The ID and the key of a campaign cannot be changed.
    pub async fn update_scorecard_campaign_with_http_info(
        &self,
        campaign_id: String,
        body: crate::datadogV2::model::UpdateCampaignRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CampaignResponse>,
        datadog::Error<UpdateScorecardCampaignError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_scorecard_campaign";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/campaigns/{campaign_id}",
            local_configuration.get_operation_host(local_operation_id),
            campaign_id = datadog::urlencode(campaign_id)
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
            match serde_json::from_str::<crate::datadogV2::model::CampaignResponse>(&local_content)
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
            let local_entity: Option<UpdateScorecardCampaignError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates multiple scorecard rule outcomes in a single batched request.
    pub async fn update_scorecard_outcomes(
        &self,
        body: crate::datadogV2::model::UpdateOutcomesAsyncRequest,
    ) -> Result<(), datadog::Error<UpdateScorecardOutcomesError>> {
        match self.update_scorecard_outcomes_with_http_info(body).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Updates multiple scorecard rule outcomes in a single batched request.
    pub async fn update_scorecard_outcomes_with_http_info(
        &self,
        body: crate::datadogV2::model::UpdateOutcomesAsyncRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<UpdateScorecardOutcomesError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_scorecard_outcomes";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/outcomes",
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
            let local_entity: Option<UpdateScorecardOutcomesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates an existing rule. The update replaces the rule: an omitted `description`, `owner`, or scope is cleared, and an omitted `enabled` becomes `true`.
    /// An omitted `level` is kept, and omitting both `policy_type` and `policy_definition` keeps the stored policy.
    /// For a rule defined in a Git repository, the policy and scope in the request are ignored.
    /// A rule name already used in the organization, an unknown `scorecard_id`, or an invalid DDSQL query returns 400. For an invalid query, the `code` field of the error in the raw response body is the reason, such as `invalid_syntax` or `missing_columns`.
    pub async fn update_scorecard_rule(
        &self,
        rule_id: String,
        body: crate::datadogV2::model::UpdateRuleRequest,
    ) -> Result<crate::datadogV2::model::UpdateRuleResponse, datadog::Error<UpdateScorecardRuleError>>
    {
        match self
            .update_scorecard_rule_with_http_info(rule_id, body)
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

    /// Updates an existing rule. The update replaces the rule: an omitted `description`, `owner`, or scope is cleared, and an omitted `enabled` becomes `true`.
    /// An omitted `level` is kept, and omitting both `policy_type` and `policy_definition` keeps the stored policy.
    /// For a rule defined in a Git repository, the policy and scope in the request are ignored.
    /// A rule name already used in the organization, an unknown `scorecard_id`, or an invalid DDSQL query returns 400. For an invalid query, the `code` field of the error in the raw response body is the reason, such as `invalid_syntax` or `missing_columns`.
    pub async fn update_scorecard_rule_with_http_info(
        &self,
        rule_id: String,
        body: crate::datadogV2::model::UpdateRuleRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::UpdateRuleResponse>,
        datadog::Error<UpdateScorecardRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_scorecard_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/scorecard/rules/{rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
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
            match serde_json::from_str::<crate::datadogV2::model::UpdateRuleResponse>(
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
            let local_entity: Option<UpdateScorecardRuleError> =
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
