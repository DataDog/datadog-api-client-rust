// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Cloud SIEM-specific scoring fields for a single contributor.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EntityRiskContributorCustom {
    /// Number of firings that counted toward the score. Only set for detection-rule contributors.
    #[serde(rename = "counted_firings")]
    pub counted_firings: Option<i64>,
    /// Log sources evaluated by the detection rule. Only set for detection-rule contributors.
    #[serde(rename = "log_sources")]
    pub log_sources: Option<Vec<String>>,
    /// How a contributor or modifier affects the risk score.
    #[serde(rename = "score_contribution")]
    pub score_contribution: crate::datadogV2::model::EntityRiskScoreContribution,
    /// Total number of times the rule fired. Only set for detection-rule contributors.
    #[serde(rename = "total_firings")]
    pub total_firings: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EntityRiskContributorCustom {
    pub fn new(
        score_contribution: crate::datadogV2::model::EntityRiskScoreContribution,
    ) -> EntityRiskContributorCustom {
        EntityRiskContributorCustom {
            counted_firings: None,
            log_sources: None,
            score_contribution,
            total_firings: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn counted_firings(mut self, value: i64) -> Self {
        self.counted_firings = Some(value);
        self
    }

    pub fn log_sources(mut self, value: Vec<String>) -> Self {
        self.log_sources = Some(value);
        self
    }

    pub fn total_firings(mut self, value: i64) -> Self {
        self.total_firings = Some(value);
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

impl<'de> Deserialize<'de> for EntityRiskContributorCustom {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EntityRiskContributorCustomVisitor;
        impl<'a> Visitor<'a> for EntityRiskContributorCustomVisitor {
            type Value = EntityRiskContributorCustom;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut counted_firings: Option<i64> = None;
                let mut log_sources: Option<Vec<String>> = None;
                let mut score_contribution: Option<
                    crate::datadogV2::model::EntityRiskScoreContribution,
                > = None;
                let mut total_firings: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "counted_firings" => {
                            if v.is_null() {
                                continue;
                            }
                            counted_firings =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "log_sources" => {
                            if v.is_null() {
                                continue;
                            }
                            log_sources =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "score_contribution" => {
                            score_contribution =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total_firings" => {
                            if v.is_null() {
                                continue;
                            }
                            total_firings =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let score_contribution = score_contribution
                    .ok_or_else(|| M::Error::missing_field("score_contribution"))?;

                let content = EntityRiskContributorCustom {
                    counted_firings,
                    log_sources,
                    score_contribution,
                    total_firings,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EntityRiskContributorCustomVisitor)
    }
}
