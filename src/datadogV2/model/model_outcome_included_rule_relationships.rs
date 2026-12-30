// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Resources related to the included rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OutcomeIncludedRuleRelationships {
    /// The execution state of the rule, returned with `include=rule,execution_state`. The resource is in `included`.
    #[serde(rename = "execution_state")]
    pub execution_state: Option<crate::datadogV2::model::OutcomeIncludedRuleExecutionState>,
    /// Relationship data for a rule.
    #[serde(rename = "scorecard")]
    pub scorecard: Option<crate::datadogV2::model::RelationshipToRuleData>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OutcomeIncludedRuleRelationships {
    pub fn new() -> OutcomeIncludedRuleRelationships {
        OutcomeIncludedRuleRelationships {
            execution_state: None,
            scorecard: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn execution_state(
        mut self,
        value: crate::datadogV2::model::OutcomeIncludedRuleExecutionState,
    ) -> Self {
        self.execution_state = Some(value);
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

impl Default for OutcomeIncludedRuleRelationships {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OutcomeIncludedRuleRelationships {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OutcomeIncludedRuleRelationshipsVisitor;
        impl<'a> Visitor<'a> for OutcomeIncludedRuleRelationshipsVisitor {
            type Value = OutcomeIncludedRuleRelationships;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut execution_state: Option<
                    crate::datadogV2::model::OutcomeIncludedRuleExecutionState,
                > = None;
                let mut scorecard: Option<crate::datadogV2::model::RelationshipToRuleData> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "execution_state" => {
                            if v.is_null() {
                                continue;
                            }
                            execution_state =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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

                let content = OutcomeIncludedRuleRelationships {
                    execution_state,
                    scorecard,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OutcomeIncludedRuleRelationshipsVisitor)
    }
}
