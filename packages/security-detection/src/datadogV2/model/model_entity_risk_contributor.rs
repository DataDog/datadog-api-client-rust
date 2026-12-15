// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A single contributor to an entity's risk score.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EntityRiskContributor {
    /// Cloud SIEM-specific scoring fields for a single contributor.
    #[serde(rename = "custom")]
    pub custom: crate::datadogV2::model::EntityRiskContributorCustom,
    /// Identifier of the finding behind this contributor. Only set for misconfiguration and identity-risk contributors.
    #[serde(rename = "finding_id")]
    pub finding_id: Option<String>,
    /// Timestamp when the contributor was last seen (Unix milliseconds). For misconfiguration and identity-risk contributors, this value is the timestamp when the finding was first seen.
    #[serde(rename = "last_seen_at")]
    pub last_seen_at: i64,
    /// Identifier of the detection rule. Only set for detection-rule contributors.
    #[serde(rename = "rule_id")]
    pub rule_id: Option<String>,
    /// Name of the rule or policy behind this contributor.
    #[serde(rename = "rule_name")]
    pub rule_name: Option<String>,
    /// Severity level based on risk score
    #[serde(rename = "severity")]
    pub severity: crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity,
    /// Identifiers of the security signals behind this contributor. Only set for detection-rule contributors.
    #[serde(rename = "signal_ids")]
    pub signal_ids: Option<Vec<String>>,
    /// The contributor type.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::EntityRiskContributorType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EntityRiskContributor {
    pub fn new(
        custom: crate::datadogV2::model::EntityRiskContributorCustom,
        last_seen_at: i64,
        severity: crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity,
        type_: crate::datadogV2::model::EntityRiskContributorType,
    ) -> EntityRiskContributor {
        EntityRiskContributor {
            custom,
            finding_id: None,
            last_seen_at,
            rule_id: None,
            rule_name: None,
            severity,
            signal_ids: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn finding_id(mut self, value: String) -> Self {
        self.finding_id = Some(value);
        self
    }

    pub fn rule_id(mut self, value: String) -> Self {
        self.rule_id = Some(value);
        self
    }

    pub fn rule_name(mut self, value: String) -> Self {
        self.rule_name = Some(value);
        self
    }

    pub fn signal_ids(mut self, value: Vec<String>) -> Self {
        self.signal_ids = Some(value);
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

impl<'de> Deserialize<'de> for EntityRiskContributor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EntityRiskContributorVisitor;
        impl<'a> Visitor<'a> for EntityRiskContributorVisitor {
            type Value = EntityRiskContributor;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut custom: Option<crate::datadogV2::model::EntityRiskContributorCustom> = None;
                let mut finding_id: Option<String> = None;
                let mut last_seen_at: Option<i64> = None;
                let mut rule_id: Option<String> = None;
                let mut rule_name: Option<String> = None;
                let mut severity: Option<
                    crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity,
                > = None;
                let mut signal_ids: Option<Vec<String>> = None;
                let mut type_: Option<crate::datadogV2::model::EntityRiskContributorType> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "custom" => {
                            custom = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "finding_id" => {
                            if v.is_null() {
                                continue;
                            }
                            finding_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_seen_at" => {
                            last_seen_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_id" => {
                            if v.is_null() {
                                continue;
                            }
                            rule_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_name" => {
                            if v.is_null() {
                                continue;
                            }
                            rule_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "severity" => {
                            severity = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _severity) = severity {
                                match _severity {
                                    crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity::UnparsedObject(_severity) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "signal_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            signal_ids = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::EntityRiskContributorType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let custom = custom.ok_or_else(|| M::Error::missing_field("custom"))?;
                let last_seen_at =
                    last_seen_at.ok_or_else(|| M::Error::missing_field("last_seen_at"))?;
                let severity = severity.ok_or_else(|| M::Error::missing_field("severity"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = EntityRiskContributor {
                    custom,
                    finding_id,
                    last_seen_at,
                    rule_id,
                    rule_name,
                    severity,
                    signal_ids,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EntityRiskContributorVisitor)
    }
}
