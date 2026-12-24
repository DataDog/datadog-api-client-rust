// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Update attributes. A nonempty name is required, even for partial updates.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionPlatformUpdateSavedActionRequestAttributes {
    /// Action display name.
    #[serde(rename = "actionDisplayName")]
    pub action_display_name: Option<String>,
    /// Fully qualified action name.
    #[serde(rename = "actionFqn")]
    pub action_fqn: Option<String>,
    /// Saved action description.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Saved action name.
    #[serde(rename = "name")]
    pub name: String,
    /// Saved action configuration supplied on write. The integration is computed by the server.
    #[serde(rename = "snippetData")]
    pub snippet_data: Option<crate::datadogV2::model::ActionPlatformSavedActionRequestSnippet>,
    /// Saved action visibility.
    #[serde(rename = "visibility")]
    pub visibility: Option<crate::datadogV2::model::ActionPlatformSavedActionAttributesVisibility>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ActionPlatformUpdateSavedActionRequestAttributes {
    pub fn new(name: String) -> ActionPlatformUpdateSavedActionRequestAttributes {
        ActionPlatformUpdateSavedActionRequestAttributes {
            action_display_name: None,
            action_fqn: None,
            description: None,
            name,
            snippet_data: None,
            visibility: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn action_display_name(mut self, value: String) -> Self {
        self.action_display_name = Some(value);
        self
    }

    pub fn action_fqn(mut self, value: String) -> Self {
        self.action_fqn = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn snippet_data(
        mut self,
        value: crate::datadogV2::model::ActionPlatformSavedActionRequestSnippet,
    ) -> Self {
        self.snippet_data = Some(value);
        self
    }

    pub fn visibility(
        mut self,
        value: crate::datadogV2::model::ActionPlatformSavedActionAttributesVisibility,
    ) -> Self {
        self.visibility = Some(value);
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

impl<'de> Deserialize<'de> for ActionPlatformUpdateSavedActionRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ActionPlatformUpdateSavedActionRequestAttributesVisitor;
        impl<'a> Visitor<'a> for ActionPlatformUpdateSavedActionRequestAttributesVisitor {
            type Value = ActionPlatformUpdateSavedActionRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action_display_name: Option<String> = None;
                let mut action_fqn: Option<String> = None;
                let mut description: Option<String> = None;
                let mut name: Option<String> = None;
                let mut snippet_data: Option<
                    crate::datadogV2::model::ActionPlatformSavedActionRequestSnippet,
                > = None;
                let mut visibility: Option<
                    crate::datadogV2::model::ActionPlatformSavedActionAttributesVisibility,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "actionDisplayName" => {
                            if v.is_null() {
                                continue;
                            }
                            action_display_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "actionFqn" => {
                            if v.is_null() {
                                continue;
                            }
                            action_fqn = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "snippetData" => {
                            if v.is_null() {
                                continue;
                            }
                            snippet_data =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "visibility" => {
                            if v.is_null() {
                                continue;
                            }
                            visibility = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _visibility) = visibility {
                                match _visibility {
                                    crate::datadogV2::model::ActionPlatformSavedActionAttributesVisibility::UnparsedObject(_visibility) => {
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
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = ActionPlatformUpdateSavedActionRequestAttributes {
                    action_display_name,
                    action_fqn,
                    description,
                    name,
                    snippet_data,
                    visibility,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ActionPlatformUpdateSavedActionRequestAttributesVisitor)
    }
}
