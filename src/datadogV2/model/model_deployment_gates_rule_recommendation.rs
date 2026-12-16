// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The follow-up action suggested for a failed Bits Deployment Analysis rule.
/// Only set when a Bits Deployment Analysis rule fails, including in dry-run mode.
/// Recommendations from dry-run rules or gates are informational; check both
/// the rule-level and gate-level `dry_run` flags before acting on the action.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeploymentGatesRuleRecommendation {
    /// The suggested follow-up action.
    /// - `rollback`: Roll the deployment back.
    /// - `roll_forward`: Keep the deployment and ship a fix forward.
    /// - `none`: No appropriate follow-up could be identified.
    #[serde(rename = "action")]
    pub action: crate::datadogV2::model::DeploymentGatesRuleRecommendationAction,
    /// Why the action is recommended.
    #[serde(rename = "rationale")]
    pub rationale: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DeploymentGatesRuleRecommendation {
    pub fn new(
        action: crate::datadogV2::model::DeploymentGatesRuleRecommendationAction,
        rationale: String,
    ) -> DeploymentGatesRuleRecommendation {
        DeploymentGatesRuleRecommendation {
            action,
            rationale,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for DeploymentGatesRuleRecommendation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DeploymentGatesRuleRecommendationVisitor;
        impl<'a> Visitor<'a> for DeploymentGatesRuleRecommendationVisitor {
            type Value = DeploymentGatesRuleRecommendation;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action: Option<
                    crate::datadogV2::model::DeploymentGatesRuleRecommendationAction,
                > = None;
                let mut rationale: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "action" => {
                            action = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _action) = action {
                                match _action {
                                    crate::datadogV2::model::DeploymentGatesRuleRecommendationAction::UnparsedObject(_action) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "rationale" => {
                            rationale = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let action = action.ok_or_else(|| M::Error::missing_field("action"))?;
                let rationale = rationale.ok_or_else(|| M::Error::missing_field("rationale"))?;

                let content = DeploymentGatesRuleRecommendation {
                    action,
                    rationale,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DeploymentGatesRuleRecommendationVisitor)
    }
}
