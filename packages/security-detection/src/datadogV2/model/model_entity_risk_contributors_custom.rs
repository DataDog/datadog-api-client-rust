// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Cloud SIEM-specific scoring data for the entity.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EntityRiskContributorsCustom {
    /// Top contributors across all types, selected by score impact. The `sort` parameter controls their order. Detection-rule contributors are grouped by rule ID, rule title, and severity, so a single rule may produce multiple entries at different severities.
    #[serde(rename = "contributors")]
    pub contributors: Vec<crate::datadogV2::model::EntityRiskContributor>,
    /// Entity-level modifiers applied to the risk score.
    #[serde(rename = "score_modifiers")]
    pub score_modifiers: Option<Vec<crate::datadogV2::model::EntityRiskScoreModifier>>,
    /// Per-type composition of the entity's risk score.
    #[serde(rename = "stats_by_type")]
    pub stats_by_type: Vec<crate::datadogV2::model::EntityRiskContributorTypeStats>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EntityRiskContributorsCustom {
    pub fn new(
        contributors: Vec<crate::datadogV2::model::EntityRiskContributor>,
        stats_by_type: Vec<crate::datadogV2::model::EntityRiskContributorTypeStats>,
    ) -> EntityRiskContributorsCustom {
        EntityRiskContributorsCustom {
            contributors,
            score_modifiers: None,
            stats_by_type,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn score_modifiers(
        mut self,
        value: Vec<crate::datadogV2::model::EntityRiskScoreModifier>,
    ) -> Self {
        self.score_modifiers = Some(value);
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

impl<'de> Deserialize<'de> for EntityRiskContributorsCustom {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EntityRiskContributorsCustomVisitor;
        impl<'a> Visitor<'a> for EntityRiskContributorsCustomVisitor {
            type Value = EntityRiskContributorsCustom;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut contributors: Option<Vec<crate::datadogV2::model::EntityRiskContributor>> =
                    None;
                let mut score_modifiers: Option<
                    Vec<crate::datadogV2::model::EntityRiskScoreModifier>,
                > = None;
                let mut stats_by_type: Option<
                    Vec<crate::datadogV2::model::EntityRiskContributorTypeStats>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "contributors" => {
                            contributors =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "score_modifiers" => {
                            if v.is_null() {
                                continue;
                            }
                            score_modifiers =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "stats_by_type" => {
                            stats_by_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let contributors =
                    contributors.ok_or_else(|| M::Error::missing_field("contributors"))?;
                let stats_by_type =
                    stats_by_type.ok_or_else(|| M::Error::missing_field("stats_by_type"))?;

                let content = EntityRiskContributorsCustom {
                    contributors,
                    score_modifiers,
                    stats_by_type,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EntityRiskContributorsCustomVisitor)
    }
}
