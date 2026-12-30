// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a rule execution state.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleIncludedExecutionStateAttributes {
    /// The latest run of one step of a rule execution. `evaluation` computes the outcomes of the rule; `indexing` makes them visible in scores and campaigns.
    #[serde(rename = "evaluation")]
    pub evaluation: Option<crate::datadogV2::model::RuleExecutionLifecycle>,
    /// The latest run of one step of a rule execution. `evaluation` computes the outcomes of the rule; `indexing` makes them visible in scores and campaigns.
    #[serde(rename = "indexing")]
    pub indexing: Option<crate::datadogV2::model::RuleExecutionLifecycle>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RuleIncludedExecutionStateAttributes {
    pub fn new() -> RuleIncludedExecutionStateAttributes {
        RuleIncludedExecutionStateAttributes {
            evaluation: None,
            indexing: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn evaluation(mut self, value: crate::datadogV2::model::RuleExecutionLifecycle) -> Self {
        self.evaluation = Some(value);
        self
    }

    pub fn indexing(mut self, value: crate::datadogV2::model::RuleExecutionLifecycle) -> Self {
        self.indexing = Some(value);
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

impl Default for RuleIncludedExecutionStateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for RuleIncludedExecutionStateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RuleIncludedExecutionStateAttributesVisitor;
        impl<'a> Visitor<'a> for RuleIncludedExecutionStateAttributesVisitor {
            type Value = RuleIncludedExecutionStateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut evaluation: Option<crate::datadogV2::model::RuleExecutionLifecycle> = None;
                let mut indexing: Option<crate::datadogV2::model::RuleExecutionLifecycle> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "evaluation" => {
                            if v.is_null() {
                                continue;
                            }
                            evaluation = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "indexing" => {
                            if v.is_null() {
                                continue;
                            }
                            indexing = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = RuleIncludedExecutionStateAttributes {
                    evaluation,
                    indexing,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RuleIncludedExecutionStateAttributesVisitor)
    }
}
