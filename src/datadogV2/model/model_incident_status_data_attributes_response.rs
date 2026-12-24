// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an incident status.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentStatusDataAttributesResponse {
    /// Timestamp when the status was deleted. Only set on deleted statuses.
    #[serde(
        rename = "archived_at",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub archived_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// The lifecycle category of the status. Incidents in a `live` status are ongoing; incidents in a `resolved` or `completed` status are no longer ongoing.
    #[serde(rename = "category")]
    pub category: crate::datadogV2::model::IncidentStatusCategory,
    /// The color used to display the status.
    #[serde(rename = "color")]
    pub color: crate::datadogV2::model::IncidentStatusColor,
    /// Timestamp when the status was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// A description of the status.
    #[serde(
        rename = "description",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub description: Option<Option<String>>,
    /// The display name of the status, derived from the name.
    #[serde(rename = "display_name")]
    pub display_name: String,
    /// Whether the status can be selected for incidents.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// Whether new incidents of this incident type start in this status.
    #[serde(rename = "is_default")]
    pub is_default: bool,
    /// Timestamp when the status was last modified.
    #[serde(rename = "modified_at")]
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// The name of the status. Unique within an incident type.
    #[serde(rename = "name")]
    pub name: String,
    /// A decimal number, as a string, that sets the position of the status within its category. Statuses are sorted by ascending ordinal.
    #[serde(rename = "ordinal")]
    pub ordinal: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentStatusDataAttributesResponse {
    pub fn new(
        category: crate::datadogV2::model::IncidentStatusCategory,
        color: crate::datadogV2::model::IncidentStatusColor,
        created_at: chrono::DateTime<chrono::Utc>,
        display_name: String,
        enabled: bool,
        is_default: bool,
        modified_at: chrono::DateTime<chrono::Utc>,
        name: String,
    ) -> IncidentStatusDataAttributesResponse {
        IncidentStatusDataAttributesResponse {
            archived_at: None,
            category,
            color,
            created_at,
            description: None,
            display_name,
            enabled,
            is_default,
            modified_at,
            name,
            ordinal: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn archived_at(mut self, value: Option<chrono::DateTime<chrono::Utc>>) -> Self {
        self.archived_at = Some(value);
        self
    }

    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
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

impl<'de> Deserialize<'de> for IncidentStatusDataAttributesResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentStatusDataAttributesResponseVisitor;
        impl<'a> Visitor<'a> for IncidentStatusDataAttributesResponseVisitor {
            type Value = IncidentStatusDataAttributesResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut archived_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut category: Option<crate::datadogV2::model::IncidentStatusCategory> = None;
                let mut color: Option<crate::datadogV2::model::IncidentStatusColor> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut description: Option<Option<String>> = None;
                let mut display_name: Option<String> = None;
                let mut enabled: Option<bool> = None;
                let mut is_default: Option<bool> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut name: Option<String> = None;
                let mut ordinal: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "archived_at" => {
                            archived_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "category" => {
                            category = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _category) = category {
                                match _category {
                                    crate::datadogV2::model::IncidentStatusCategory::UnparsedObject(_category) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "color" => {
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
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "display_name" => {
                            display_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_default" => {
                            is_default = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let category = category.ok_or_else(|| M::Error::missing_field("category"))?;
                let color = color.ok_or_else(|| M::Error::missing_field("color"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let display_name =
                    display_name.ok_or_else(|| M::Error::missing_field("display_name"))?;
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let is_default = is_default.ok_or_else(|| M::Error::missing_field("is_default"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = IncidentStatusDataAttributesResponse {
                    archived_at,
                    category,
                    color,
                    created_at,
                    description,
                    display_name,
                    enabled,
                    is_default,
                    modified_at,
                    name,
                    ordinal,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentStatusDataAttributesResponseVisitor)
    }
}
