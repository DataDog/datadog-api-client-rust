// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for updating an incident status. Omitted attributes are left unchanged. A status's name and category cannot be changed.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentStatusPatchDataAttributesRequest {
    /// The color used to display the status.
    #[serde(rename = "color")]
    pub color: Option<crate::datadogV2::model::IncidentStatusColor>,
    /// A description of the status.
    #[serde(
        rename = "description",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub description: Option<Option<String>>,
    /// Whether the status can be selected for incidents. The default status must stay enabled.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// Set to `true` to make this the default status for its incident type. The previous default status becomes non-default. The default status cannot be unset directly.
    #[serde(rename = "is_default")]
    pub is_default: Option<bool>,
    /// A decimal number, as a string, that sets the position of the status within its category. To move a status between two others, use a value between their ordinals.
    #[serde(rename = "ordinal")]
    pub ordinal: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentStatusPatchDataAttributesRequest {
    pub fn new() -> IncidentStatusPatchDataAttributesRequest {
        IncidentStatusPatchDataAttributesRequest {
            color: None,
            description: None,
            enabled: None,
            is_default: None,
            ordinal: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn color(mut self, value: crate::datadogV2::model::IncidentStatusColor) -> Self {
        self.color = Some(value);
        self
    }

    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    pub fn ordinal(mut self, value: String) -> Self {
        self.ordinal = Some(value);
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

impl Default for IncidentStatusPatchDataAttributesRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for IncidentStatusPatchDataAttributesRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentStatusPatchDataAttributesRequestVisitor;
        impl<'a> Visitor<'a> for IncidentStatusPatchDataAttributesRequestVisitor {
            type Value = IncidentStatusPatchDataAttributesRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut color: Option<crate::datadogV2::model::IncidentStatusColor> = None;
                let mut description: Option<Option<String>> = None;
                let mut enabled: Option<bool> = None;
                let mut is_default: Option<bool> = None;
                let mut ordinal: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "color" => {
                            if v.is_null() {
                                continue;
                            }
                            color = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _color) = color {
                                match _color {
                                    crate::datadogV2::model::IncidentStatusColor::UnparsedObject(_color) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_default" => {
                            if v.is_null() {
                                continue;
                            }
                            is_default = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ordinal" => {
                            if v.is_null() {
                                continue;
                            }
                            ordinal = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = IncidentStatusPatchDataAttributesRequest {
                    color,
                    description,
                    enabled,
                    is_default,
                    ordinal,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentStatusPatchDataAttributesRequestVisitor)
    }
}
