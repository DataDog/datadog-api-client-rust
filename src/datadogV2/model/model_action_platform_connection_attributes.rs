// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Action connection attributes.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionPlatformConnectionAttributes {
    /// Whether the caller may resolve credentials.
    #[serde(rename = "acting_user_can_resolve")]
    pub acting_user_can_resolve: Option<bool>,
    /// Creation timestamp.
    #[serde(rename = "created_at")]
    pub created_at: Option<String>,
    /// Connection description.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Connection environment.
    #[serde(rename = "environment")]
    pub environment: Option<String>,
    /// External secrets manager configuration.
    #[serde(
        rename = "external_secrets_manager",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub external_secrets_manager:
        Option<Option<std::collections::BTreeMap<String, serde_json::Value>>>,
    /// Integration-specific connection configuration.
    #[serde(rename = "integration")]
    pub integration: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Whether the connection is a favorite.
    #[serde(rename = "is_favorite")]
    pub is_favorite: Option<bool>,
    /// Last update timestamp.
    #[serde(rename = "last_updated")]
    pub last_updated: Option<String>,
    /// Connection name.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Runner identifier.
    #[serde(
        rename = "runner_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub runner_id: Option<Option<String>>,
    /// Connection tags.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ActionPlatformConnectionAttributes {
    pub fn new() -> ActionPlatformConnectionAttributes {
        ActionPlatformConnectionAttributes {
            acting_user_can_resolve: None,
            created_at: None,
            description: None,
            environment: None,
            external_secrets_manager: None,
            integration: None,
            is_favorite: None,
            last_updated: None,
            name: None,
            runner_id: None,
            tags: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn acting_user_can_resolve(mut self, value: bool) -> Self {
        self.acting_user_can_resolve = Some(value);
        self
    }

    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn environment(mut self, value: String) -> Self {
        self.environment = Some(value);
        self
    }

    pub fn external_secrets_manager(
        mut self,
        value: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    ) -> Self {
        self.external_secrets_manager = Some(value);
        self
    }

    pub fn integration(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.integration = Some(value);
        self
    }

    pub fn is_favorite(mut self, value: bool) -> Self {
        self.is_favorite = Some(value);
        self
    }

    pub fn last_updated(mut self, value: String) -> Self {
        self.last_updated = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn runner_id(mut self, value: Option<String>) -> Self {
        self.runner_id = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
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

impl Default for ActionPlatformConnectionAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ActionPlatformConnectionAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ActionPlatformConnectionAttributesVisitor;
        impl<'a> Visitor<'a> for ActionPlatformConnectionAttributesVisitor {
            type Value = ActionPlatformConnectionAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut acting_user_can_resolve: Option<bool> = None;
                let mut created_at: Option<String> = None;
                let mut description: Option<String> = None;
                let mut environment: Option<String> = None;
                let mut external_secrets_manager: Option<
                    Option<std::collections::BTreeMap<String, serde_json::Value>>,
                > = None;
                let mut integration: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut is_favorite: Option<bool> = None;
                let mut last_updated: Option<String> = None;
                let mut name: Option<String> = None;
                let mut runner_id: Option<Option<String>> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "acting_user_can_resolve" => {
                            if v.is_null() {
                                continue;
                            }
                            acting_user_can_resolve =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "environment" => {
                            if v.is_null() {
                                continue;
                            }
                            environment =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "external_secrets_manager" => {
                            external_secrets_manager =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "integration" => {
                            if v.is_null() {
                                continue;
                            }
                            integration =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_favorite" => {
                            if v.is_null() {
                                continue;
                            }
                            is_favorite =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_updated" => {
                            if v.is_null() {
                                continue;
                            }
                            last_updated =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "runner_id" => {
                            runner_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ActionPlatformConnectionAttributes {
                    acting_user_can_resolve,
                    created_at,
                    description,
                    environment,
                    external_secrets_manager,
                    integration,
                    is_favorite,
                    last_updated,
                    name,
                    runner_id,
                    tags,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ActionPlatformConnectionAttributesVisitor)
    }
}
