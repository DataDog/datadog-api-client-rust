// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for creating or updating a rule. Server-managed fields (created_at, modified_at, custom) are excluded.
/// Set the scorecard with one of `scorecard_id` or `scorecard_name`. When both are sent, `scorecard_id` is used.
/// For a rule defined in a Git repository (`source_repo_id` or `source_file_path` is set), an update ignores the policy and scope fields and changes only the other attributes.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleAttributesRequest {
    /// The scorecard name to which this rule must belong. Use `scorecard_name` instead.
    #[deprecated]
    #[serde(rename = "category")]
    pub category: Option<String>,
    /// Explanation of the rule.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// If enabled, the rule is calculated as part of the score.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// The maturity level of the rule (1, 2, or 3).
    #[serde(rename = "level")]
    pub level: Option<i32>,
    /// Name of the rule. Must be unique in the organization; a duplicate name returns 400.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Handle of the team that owns the rule. Datadog does not check that the team exists.
    #[serde(rename = "owner")]
    pub owner: Option<String>,
    /// The DDSQL query that evaluates the rule, required when `policy_type` is `ddsql`.
    /// The query must be a single `SELECT` statement that returns these string columns. Other columns are ignored.
    /// - `entity_kind`: the kind of the entity, for example `service`.
    /// - `entity_key`: the name of the entity, for example `my-service`. Together with `entity_kind`, it must form a valid entity reference.
    /// - `state`: `pass`, `fail`, or `skip`. The column must be able to produce both `pass` and `fail`, for example with `CASE WHEN ... THEN 'pass' ELSE 'fail' END AS state`.
    ///
    /// An entity can appear in several rows only with the same state, and the query can return at most 100,000 entities. The query cannot use common table expressions (`WITH`) or set operations (`UNION`, `INTERSECT`, `EXCEPT`).
    /// It can read these tables: `dd.services`, `dd.queues`, `dd.datastores`, `dd.systems`, `dd.teams`, `dd.monitors`, `dd.monitor_groups`, `dd.service_level_objectives`, `dd.service_deployments`, `dd.logs`, `dd.oncall_units`, and `dd.services_to_oncall_units`. Some organizations can also read infrastructure tables.
    /// The entities the rule applies to are the ones the query returns: put the entity filter in the query's `WHERE` clause rather than in `policy_scope`.
    ///
    /// Datadog runs the query when the rule is saved. A query that reads data the user cannot access returns 403. An invalid query returns 400, and the error in the raw response body has one of these values in its `code` field: `timeout`, `invalid_syntax`, `result_too_large`, `cte_not_allowed`, `set_operation_not_allowed`, `unsupported_table`, `invalid_state_definition`, `missing_columns`, `invalid_state`, or `invalid_entity`.
    ///
    /// Examples:
    /// - Services with a deployment recorded in `dd.service_deployments` pass: `SELECT 'service' AS entity_kind, service.name AS entity_key, CASE WHEN service.name IN (SELECT service_name FROM dd.service_deployments) THEN 'pass' ELSE 'fail' END AS state FROM dd.services AS service WHERE service.is_archived = FALSE`
    /// - Services with at least one contact pass: `SELECT 'service' AS entity_kind, s.name AS entity_key, CASE WHEN BOOL_OR(contact IS NOT NULL) THEN 'pass' ELSE 'fail' END AS state FROM dd.services AS s LEFT JOIN json_array_elements(s.contacts) AS contact ON true WHERE s.is_archived = FALSE GROUP BY s.name`
    #[serde(rename = "policy_definition")]
    pub policy_definition: Option<String>,
    /// The entities a rule or campaign applies to, as one entity query per kind. Replaces `scope_query` on rules and `entity_scope` on campaigns; do not send both.
    #[serde(rename = "policy_scope")]
    pub policy_scope: Option<crate::datadogV2::model::ScorecardPolicyScope>,
    /// How the rule is evaluated. `ddsql` evaluates the DDSQL query in `policy_definition`. `manual` takes its outcomes from a linked workflow or from the outcomes API, and must be sent without `policy_definition`.
    /// `policy_type` and `policy_definition` go together: send both for a `ddsql` rule, and an invalid query returns 400.
    /// On create, only `ddsql` is accepted. To create a manual rule, omit `policy_type` and `policy_definition`.
    /// On update, omitting both keeps the stored policy, and `manual` removes the DDSQL query.
    #[serde(rename = "policy_type")]
    pub policy_type: Option<crate::datadogV2::model::RulePolicyType>,
    /// The legacy query that filters which entities this rule applies to. Use `policy_scope` instead. Do not send both.
    #[deprecated]
    #[serde(rename = "scope_query")]
    pub scope_query: Option<String>,
    /// ID of an existing scorecard the rule belongs to. An unknown ID returns 400.
    #[serde(rename = "scorecard_id")]
    pub scorecard_id: Option<String>,
    /// Name of the scorecard the rule belongs to. The scorecard is created if no scorecard has this name. A scorecard is deleted when its last rule is deleted.
    #[serde(rename = "scorecard_name")]
    pub scorecard_name: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RuleAttributesRequest {
    pub fn new() -> RuleAttributesRequest {
        #[allow(deprecated)]
        RuleAttributesRequest {
            category: None,
            description: None,
            enabled: None,
            level: None,
            name: None,
            owner: None,
            policy_definition: None,
            policy_scope: None,
            policy_type: None,
            scope_query: None,
            scorecard_id: None,
            scorecard_name: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn level(mut self, value: i32) -> Self {
        self.level = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn owner(mut self, value: String) -> Self {
        self.owner = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn policy_definition(mut self, value: String) -> Self {
        self.policy_definition = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn policy_scope(mut self, value: crate::datadogV2::model::ScorecardPolicyScope) -> Self {
        self.policy_scope = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn policy_type(mut self, value: crate::datadogV2::model::RulePolicyType) -> Self {
        self.policy_type = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn scope_query(mut self, value: String) -> Self {
        self.scope_query = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn scorecard_id(mut self, value: String) -> Self {
        self.scorecard_id = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn scorecard_name(mut self, value: String) -> Self {
        self.scorecard_name = Some(value);
        self
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl Default for RuleAttributesRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for RuleAttributesRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RuleAttributesRequestVisitor;
        impl<'a> Visitor<'a> for RuleAttributesRequestVisitor {
            type Value = RuleAttributesRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<String> = None;
                let mut description: Option<String> = None;
                let mut enabled: Option<bool> = None;
                let mut level: Option<i32> = None;
                let mut name: Option<String> = None;
                let mut owner: Option<String> = None;
                let mut policy_definition: Option<String> = None;
                let mut policy_scope: Option<crate::datadogV2::model::ScorecardPolicyScope> = None;
                let mut policy_type: Option<crate::datadogV2::model::RulePolicyType> = None;
                let mut scope_query: Option<String> = None;
                let mut scorecard_id: Option<String> = None;
                let mut scorecard_name: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "category" => {
                            if v.is_null() {
                                continue;
                            }
                            category = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "level" => {
                            if v.is_null() {
                                continue;
                            }
                            level = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "owner" => {
                            if v.is_null() {
                                continue;
                            }
                            owner = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "policy_definition" => {
                            if v.is_null() {
                                continue;
                            }
                            policy_definition =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "policy_scope" => {
                            if v.is_null() {
                                continue;
                            }
                            policy_scope =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "policy_type" => {
                            if v.is_null() {
                                continue;
                            }
                            policy_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _policy_type) = policy_type {
                                match _policy_type {
                                    crate::datadogV2::model::RulePolicyType::UnparsedObject(
                                        _policy_type,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "scope_query" => {
                            if v.is_null() {
                                continue;
                            }
                            scope_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scorecard_id" => {
                            if v.is_null() {
                                continue;
                            }
                            scorecard_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scorecard_name" => {
                            if v.is_null() {
                                continue;
                            }
                            scorecard_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                #[allow(deprecated)]
                let content = RuleAttributesRequest {
                    category,
                    description,
                    enabled,
                    level,
                    name,
                    owner,
                    policy_definition,
                    policy_scope,
                    policy_type,
                    scope_query,
                    scorecard_id,
                    scorecard_name,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RuleAttributesRequestVisitor)
    }
}
