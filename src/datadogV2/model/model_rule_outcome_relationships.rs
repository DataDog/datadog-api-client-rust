// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The JSON:API relationships of an outcome.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleOutcomeRelationships {
    /// The entity of the outcome. With `include=entity`, the entity is in `included`.
    #[serde(rename = "entity")]
    pub entity: Option<crate::datadogV2::model::OutcomeRelationshipEntity>,
    /// The JSON:API relationship to a scorecard outcome.
    #[serde(rename = "rule")]
    pub rule: Option<crate::datadogV2::model::RelationshipToOutcome>,
    /// Relationship data for a rule.
    #[serde(rename = "scorecard")]
    pub scorecard: Option<crate::datadogV2::model::RelationshipToRuleData>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RuleOutcomeRelationships {
    pub fn new() -> RuleOutcomeRelationships {
        RuleOutcomeRelationships {
            entity: None,
            rule: None,
            scorecard: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn entity(mut self, value: crate::datadogV2::model::OutcomeRelationshipEntity) -> Self {
        self.entity = Some(value);
        self
    }

    pub fn rule(mut self, value: crate::datadogV2::model::RelationshipToOutcome) -> Self {
        self.rule = Some(value);
        self
    }

    pub fn scorecard(mut self, value: crate::datadogV2::model::RelationshipToRuleData) -> Self {
        self.scorecard = Some(value);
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

impl Default for RuleOutcomeRelationships {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for RuleOutcomeRelationships {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RuleOutcomeRelationshipsVisitor;
        impl<'a> Visitor<'a> for RuleOutcomeRelationshipsVisitor {
            type Value = RuleOutcomeRelationships;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut entity: Option<crate::datadogV2::model::OutcomeRelationshipEntity> = None;
                let mut rule: Option<crate::datadogV2::model::RelationshipToOutcome> = None;
                let mut scorecard: Option<crate::datadogV2::model::RelationshipToRuleData> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "entity" => {
                            if v.is_null() {
                                continue;
                            }
                            entity = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule" => {
                            if v.is_null() {
                                continue;
                            }
                            rule = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scorecard" => {
                            if v.is_null() {
                                continue;
                            }
                            scorecard = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = RuleOutcomeRelationships {
                    entity,
                    rule,
                    scorecard,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RuleOutcomeRelationshipsVisitor)
    }
}
