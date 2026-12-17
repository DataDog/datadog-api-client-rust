// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of the API data scanner, replacing the current ones. For a custom scanner, every attribute is
/// replaced: `name`, `tags` and at least one of `key` or `value` are required. For a Datadog default scanner, only
/// `is_enabled` is applied and the other attributes are ignored.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityDataScannerUpdateAttributes {
    /// The description of the API data scanner.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Whether the scanner runs. `true` means the scanner runs, `false` means it does not.
    #[serde(rename = "is_enabled")]
    pub is_enabled: bool,
    /// A condition matched by an API data scanner.
    #[serde(rename = "key")]
    pub key: Option<crate::datadogV2::model::ApplicationSecurityDataScannerCondition>,
    /// The name of the API data scanner. Required for a custom scanner.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The tags of the API data scanner. `category` and `type` are required; other tags are kept as given.
    #[serde(rename = "tags")]
    pub tags: Option<crate::datadogV2::model::ApplicationSecurityDataScannerTags>,
    /// A condition matched by an API data scanner.
    #[serde(rename = "value")]
    pub value: Option<crate::datadogV2::model::ApplicationSecurityDataScannerCondition>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityDataScannerUpdateAttributes {
    pub fn new(is_enabled: bool) -> ApplicationSecurityDataScannerUpdateAttributes {
        ApplicationSecurityDataScannerUpdateAttributes {
            description: None,
            is_enabled,
            key: None,
            name: None,
            tags: None,
            value: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn key(
        mut self,
        value: crate::datadogV2::model::ApplicationSecurityDataScannerCondition,
    ) -> Self {
        self.key = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn tags(
        mut self,
        value: crate::datadogV2::model::ApplicationSecurityDataScannerTags,
    ) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn value(
        mut self,
        value: crate::datadogV2::model::ApplicationSecurityDataScannerCondition,
    ) -> Self {
        self.value = Some(value);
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

impl<'de> Deserialize<'de> for ApplicationSecurityDataScannerUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityDataScannerUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityDataScannerUpdateAttributesVisitor {
            type Value = ApplicationSecurityDataScannerUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut description: Option<String> = None;
                let mut is_enabled: Option<bool> = None;
                let mut key: Option<
                    crate::datadogV2::model::ApplicationSecurityDataScannerCondition,
                > = None;
                let mut name: Option<String> = None;
                let mut tags: Option<crate::datadogV2::model::ApplicationSecurityDataScannerTags> =
                    None;
                let mut value: Option<
                    crate::datadogV2::model::ApplicationSecurityDataScannerCondition,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_enabled" => {
                            is_enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "key" => {
                            if v.is_null() {
                                continue;
                            }
                            key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            if v.is_null() {
                                continue;
                            }
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let is_enabled = is_enabled.ok_or_else(|| M::Error::missing_field("is_enabled"))?;

                let content = ApplicationSecurityDataScannerUpdateAttributes {
                    description,
                    is_enabled,
                    key,
                    name,
                    tags,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApplicationSecurityDataScannerUpdateAttributesVisitor)
    }
}
