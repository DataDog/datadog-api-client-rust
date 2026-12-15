// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a scanning group of a target.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SensitiveDataScannerTargetGroupAttributes {
    /// Description of the group.
    #[serde(rename = "description")]
    pub description: String,
    /// Whether or not the group is enabled.
    #[serde(rename = "is_enabled")]
    pub is_enabled: bool,
    /// How the rules of the scanning group are managed. A `managed` group includes every library rule
    /// with one of its subscribed rule labels. A `user` group only includes the rules added to it.
    #[serde(rename = "management_mode")]
    pub management_mode: Option<crate::datadogV2::model::SensitiveDataScannerGroupManagementMode>,
    /// Name of the group.
    #[serde(rename = "name")]
    pub name: String,
    /// Labels of the library rules included in a managed group. Empty for a user group.
    #[serde(rename = "subscribed_rule_labels")]
    pub subscribed_rule_labels: Option<Vec<String>>,
    /// Targets the scanning group applies to. A scanning group has a single target for now.
    #[serde(rename = "targets")]
    pub targets: Vec<crate::datadogV2::model::SensitiveDataScannerGroupTarget>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SensitiveDataScannerTargetGroupAttributes {
    pub fn new(
        description: String,
        is_enabled: bool,
        name: String,
        targets: Vec<crate::datadogV2::model::SensitiveDataScannerGroupTarget>,
    ) -> SensitiveDataScannerTargetGroupAttributes {
        SensitiveDataScannerTargetGroupAttributes {
            description,
            is_enabled,
            management_mode: None,
            name,
            subscribed_rule_labels: None,
            targets,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn management_mode(
        mut self,
        value: crate::datadogV2::model::SensitiveDataScannerGroupManagementMode,
    ) -> Self {
        self.management_mode = Some(value);
        self
    }

    pub fn subscribed_rule_labels(mut self, value: Vec<String>) -> Self {
        self.subscribed_rule_labels = Some(value);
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

impl<'de> Deserialize<'de> for SensitiveDataScannerTargetGroupAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SensitiveDataScannerTargetGroupAttributesVisitor;
        impl<'a> Visitor<'a> for SensitiveDataScannerTargetGroupAttributesVisitor {
            type Value = SensitiveDataScannerTargetGroupAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut description: Option<String> = None;
                let mut is_enabled: Option<bool> = None;
                let mut management_mode: Option<
                    crate::datadogV2::model::SensitiveDataScannerGroupManagementMode,
                > = None;
                let mut name: Option<String> = None;
                let mut subscribed_rule_labels: Option<Vec<String>> = None;
                let mut targets: Option<
                    Vec<crate::datadogV2::model::SensitiveDataScannerGroupTarget>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_enabled" => {
                            is_enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "management_mode" => {
                            if v.is_null() {
                                continue;
                            }
                            management_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _management_mode) = management_mode {
                                match _management_mode {
                                    crate::datadogV2::model::SensitiveDataScannerGroupManagementMode::UnparsedObject(_management_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "subscribed_rule_labels" => {
                            if v.is_null() {
                                continue;
                            }
                            subscribed_rule_labels =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "targets" => {
                            targets = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let is_enabled = is_enabled.ok_or_else(|| M::Error::missing_field("is_enabled"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let targets = targets.ok_or_else(|| M::Error::missing_field("targets"))?;

                let content = SensitiveDataScannerTargetGroupAttributes {
                    description,
                    is_enabled,
                    management_mode,
                    name,
                    subscribed_rule_labels,
                    targets,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SensitiveDataScannerTargetGroupAttributesVisitor)
    }
}
