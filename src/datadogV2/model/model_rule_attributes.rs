// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Details of a rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleAttributes {
    /// The scorecard name to which this rule must belong. Use `scorecard_name` instead.
    #[deprecated]
    #[serde(rename = "category")]
    pub category: Option<String>,
    /// Commit of the Git repository the rule was last ingested from. Set for rules managed in Git.
    #[serde(rename = "commit_sha")]
    pub commit_sha: Option<String>,
    /// Creation time of the rule outcome.
    #[serde(rename = "created_at")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Defines if the rule is a custom rule.
    #[serde(rename = "custom")]
    pub custom: Option<bool>,
    /// Explanation of the rule.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// If enabled, the rule is calculated as part of the score.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// How a rule defined in a Git repository was ingested. Omitted for rules managed through the API or the UI.
    #[serde(rename = "ingestion_source")]
    pub ingestion_source: Option<String>,
    /// The maturity level of the rule (1, 2, or 3).
    #[serde(rename = "level")]
    pub level: Option<i32>,
    /// Time of the last rule outcome modification.
    #[serde(rename = "modified_at")]
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Name of the rule.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Handle of the team that owns the rule. Datadog does not check that the team exists.
    #[serde(rename = "owner")]
    pub owner: Option<String>,
    /// The DDSQL query that evaluates a `ddsql` rule. See `policy_definition` in the create request for the query contract.
    #[serde(rename = "policy_definition")]
    pub policy_definition: Option<String>,
    /// How the rule is evaluated: `ddsql` for a rule evaluated by the DDSQL query in `policy_definition`, or `manual` for a rule whose outcomes come from a linked workflow or from the outcomes API.
    /// Omitted for a manual rule created without a policy type. Built-in rules can return other values, such as `com.datadoghq.*` types.
    #[serde(rename = "policy_type")]
    pub policy_type: Option<String>,
    /// The legacy query that filters which entities this rule applies to.
    /// Read the `policy_scope` resource instead, returned in `included` on create and update, and with `include=policy_scope` on list.
    #[deprecated]
    #[serde(rename = "scope_query")]
    pub scope_query: Option<String>,
    /// The scorecard name to which this rule must belong.
    #[serde(rename = "scorecard_name")]
    pub scorecard_name: Option<String>,
    /// Path of the file that defines the rule in its Git repository. Set for rules managed in Git.
    #[serde(rename = "source_file_path")]
    pub source_file_path: Option<String>,
    /// ID of the Git repository that defines the rule. Set for rules managed in Git, whose policy and scope cannot be changed through the API.
    #[serde(rename = "source_repo_id")]
    pub source_repo_id: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RuleAttributes {
    pub fn new() -> RuleAttributes {
        #[allow(deprecated)]
        RuleAttributes {
            category: None,
            commit_sha: None,
            created_at: None,
            custom: None,
            description: None,
            enabled: None,
            ingestion_source: None,
            level: None,
            modified_at: None,
            name: None,
            owner: None,
            policy_definition: None,
            policy_type: None,
            scope_query: None,
            scorecard_name: None,
            source_file_path: None,
            source_repo_id: None,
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
    pub fn commit_sha(mut self, value: String) -> Self {
        self.commit_sha = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn created_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn custom(mut self, value: bool) -> Self {
        self.custom = Some(value);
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
    pub fn ingestion_source(mut self, value: String) -> Self {
        self.ingestion_source = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn level(mut self, value: i32) -> Self {
        self.level = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn modified_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.modified_at = Some(value);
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
    pub fn policy_type(mut self, value: String) -> Self {
        self.policy_type = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn scope_query(mut self, value: String) -> Self {
        self.scope_query = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn scorecard_name(mut self, value: String) -> Self {
        self.scorecard_name = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn source_file_path(mut self, value: String) -> Self {
        self.source_file_path = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn source_repo_id(mut self, value: String) -> Self {
        self.source_repo_id = Some(value);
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

impl Default for RuleAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for RuleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RuleAttributesVisitor;
        impl<'a> Visitor<'a> for RuleAttributesVisitor {
            type Value = RuleAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<String> = None;
                let mut commit_sha: Option<String> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut custom: Option<bool> = None;
                let mut description: Option<String> = None;
                let mut enabled: Option<bool> = None;
                let mut ingestion_source: Option<String> = None;
                let mut level: Option<i32> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut name: Option<String> = None;
                let mut owner: Option<String> = None;
                let mut policy_definition: Option<String> = None;
                let mut policy_type: Option<String> = None;
                let mut scope_query: Option<String> = None;
                let mut scorecard_name: Option<String> = None;
                let mut source_file_path: Option<String> = None;
                let mut source_repo_id: Option<String> = None;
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
                        "commit_sha" => {
                            if v.is_null() {
                                continue;
                            }
                            commit_sha = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "custom" => {
                            if v.is_null() {
                                continue;
                            }
                            custom = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        "ingestion_source" => {
                            if v.is_null() {
                                continue;
                            }
                            ingestion_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "level" => {
                            if v.is_null() {
                                continue;
                            }
                            level = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            if v.is_null() {
                                continue;
                            }
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        "policy_type" => {
                            if v.is_null() {
                                continue;
                            }
                            policy_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope_query" => {
                            if v.is_null() {
                                continue;
                            }
                            scope_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scorecard_name" => {
                            if v.is_null() {
                                continue;
                            }
                            scorecard_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_file_path" => {
                            if v.is_null() {
                                continue;
                            }
                            source_file_path =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_repo_id" => {
                            if v.is_null() {
                                continue;
                            }
                            source_repo_id =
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
                let content = RuleAttributes {
                    category,
                    commit_sha,
                    created_at,
                    custom,
                    description,
                    enabled,
                    ingestion_source,
                    level,
                    modified_at,
                    name,
                    owner,
                    policy_definition,
                    policy_type,
                    scope_query,
                    scorecard_name,
                    source_file_path,
                    source_repo_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RuleAttributesVisitor)
    }
}
