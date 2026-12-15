// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Aggregated statistics for one contributor type.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EntityRiskContributorTypeStats {
    /// Number of elements counted for this type. For `signals` this is the number of signal firings.
    #[serde(rename = "count")]
    pub count: i64,
    /// The contributor type these statistics describe.
    #[serde(rename = "element_type")]
    pub element_type: crate::datadogV2::model::EntityRiskContributorStatsElementType,
    /// Total risk score contributed by this type.
    #[serde(rename = "risk_score")]
    pub risk_score: f64,
    /// Number of distinct detection rules. Only set when `element_type` is `signals`.
    #[serde(rename = "rule_count")]
    pub rule_count: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EntityRiskContributorTypeStats {
    pub fn new(
        count: i64,
        element_type: crate::datadogV2::model::EntityRiskContributorStatsElementType,
        risk_score: f64,
    ) -> EntityRiskContributorTypeStats {
        EntityRiskContributorTypeStats {
            count,
            element_type,
            risk_score,
            rule_count: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn rule_count(mut self, value: i64) -> Self {
        self.rule_count = Some(value);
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

impl<'de> Deserialize<'de> for EntityRiskContributorTypeStats {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EntityRiskContributorTypeStatsVisitor;
        impl<'a> Visitor<'a> for EntityRiskContributorTypeStatsVisitor {
            type Value = EntityRiskContributorTypeStats;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut count: Option<i64> = None;
                let mut element_type: Option<
                    crate::datadogV2::model::EntityRiskContributorStatsElementType,
                > = None;
                let mut risk_score: Option<f64> = None;
                let mut rule_count: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "element_type" => {
                            element_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _element_type) = element_type {
                                match _element_type {
                                    crate::datadogV2::model::EntityRiskContributorStatsElementType::UnparsedObject(_element_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "risk_score" => {
                            risk_score = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_count" => {
                            if v.is_null() {
                                continue;
                            }
                            rule_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;
                let element_type =
                    element_type.ok_or_else(|| M::Error::missing_field("element_type"))?;
                let risk_score = risk_score.ok_or_else(|| M::Error::missing_field("risk_score"))?;

                let content = EntityRiskContributorTypeStats {
                    count,
                    element_type,
                    risk_score,
                    rule_count,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EntityRiskContributorTypeStatsVisitor)
    }
}
