// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Action bundle attributes. Property names use camel case.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionPlatformCatalogBundleAttributes {
    /// Actions in this bundle.
    #[serde(rename = "actions")]
    pub actions: Option<Vec<std::collections::BTreeMap<String, serde_json::Value>>>,
    /// Azure authorization scope.
    #[serde(rename = "azureScope")]
    pub azure_scope: Option<String>,
    /// Deprecation message.
    #[serde(rename = "deprecated")]
    pub deprecated: Option<String>,
    /// Bundle description.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Documentation URL.
    #[serde(rename = "documentationUrl")]
    pub documentation_url: Option<String>,
    /// Supported environments.
    #[serde(rename = "environments")]
    pub environments: Option<Vec<String>>,
    /// Bundle icon data.
    #[serde(rename = "iconData")]
    pub icon_data: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Integration enum name.
    #[serde(rename = "integration")]
    pub integration: Option<String>,
    /// On-behalf-of authorization metadata.
    #[serde(rename = "oboAuthRegistration")]
    pub obo_auth_registration: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Manifest schema version.
    #[serde(rename = "schemaVersion")]
    pub schema_version: Option<String>,
    /// Bundle tags.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// Bundle title.
    #[serde(rename = "title")]
    pub title: Option<String>,
    /// Named JSON schema definitions.
    #[serde(rename = "types")]
    pub types: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Bundle version.
    #[serde(rename = "version")]
    pub version: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ActionPlatformCatalogBundleAttributes {
    pub fn new() -> ActionPlatformCatalogBundleAttributes {
        ActionPlatformCatalogBundleAttributes {
            actions: None,
            azure_scope: None,
            deprecated: None,
            description: None,
            documentation_url: None,
            environments: None,
            icon_data: None,
            integration: None,
            obo_auth_registration: None,
            schema_version: None,
            tags: None,
            title: None,
            types: None,
            version: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn actions(
        mut self,
        value: Vec<std::collections::BTreeMap<String, serde_json::Value>>,
    ) -> Self {
        self.actions = Some(value);
        self
    }

    pub fn azure_scope(mut self, value: String) -> Self {
        self.azure_scope = Some(value);
        self
    }

    pub fn deprecated(mut self, value: String) -> Self {
        self.deprecated = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn documentation_url(mut self, value: String) -> Self {
        self.documentation_url = Some(value);
        self
    }

    pub fn environments(mut self, value: Vec<String>) -> Self {
        self.environments = Some(value);
        self
    }

    pub fn icon_data(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.icon_data = Some(value);
        self
    }

    pub fn integration(mut self, value: String) -> Self {
        self.integration = Some(value);
        self
    }

    pub fn obo_auth_registration(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.obo_auth_registration = Some(value);
        self
    }

    pub fn schema_version(mut self, value: String) -> Self {
        self.schema_version = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }

    pub fn types(mut self, value: std::collections::BTreeMap<String, serde_json::Value>) -> Self {
        self.types = Some(value);
        self
    }

    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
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

impl Default for ActionPlatformCatalogBundleAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ActionPlatformCatalogBundleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ActionPlatformCatalogBundleAttributesVisitor;
        impl<'a> Visitor<'a> for ActionPlatformCatalogBundleAttributesVisitor {
            type Value = ActionPlatformCatalogBundleAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut actions: Option<
                    Vec<std::collections::BTreeMap<String, serde_json::Value>>,
                > = None;
                let mut azure_scope: Option<String> = None;
                let mut deprecated: Option<String> = None;
                let mut description: Option<String> = None;
                let mut documentation_url: Option<String> = None;
                let mut environments: Option<Vec<String>> = None;
                let mut icon_data: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut integration: Option<String> = None;
                let mut obo_auth_registration: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut schema_version: Option<String> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut title: Option<String> = None;
                let mut types: Option<std::collections::BTreeMap<String, serde_json::Value>> = None;
                let mut version: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "actions" => {
                            if v.is_null() {
                                continue;
                            }
                            actions = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "azureScope" => {
                            if v.is_null() {
                                continue;
                            }
                            azure_scope =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deprecated" => {
                            if v.is_null() {
                                continue;
                            }
                            deprecated = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "documentationUrl" => {
                            if v.is_null() {
                                continue;
                            }
                            documentation_url =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "environments" => {
                            if v.is_null() {
                                continue;
                            }
                            environments =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "iconData" => {
                            if v.is_null() {
                                continue;
                            }
                            icon_data = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "integration" => {
                            if v.is_null() {
                                continue;
                            }
                            integration =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "oboAuthRegistration" => {
                            if v.is_null() {
                                continue;
                            }
                            obo_auth_registration =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "schemaVersion" => {
                            if v.is_null() {
                                continue;
                            }
                            schema_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            if v.is_null() {
                                continue;
                            }
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "types" => {
                            if v.is_null() {
                                continue;
                            }
                            types = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            if v.is_null() {
                                continue;
                            }
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ActionPlatformCatalogBundleAttributes {
                    actions,
                    azure_scope,
                    deprecated,
                    description,
                    documentation_url,
                    environments,
                    icon_data,
                    integration,
                    obo_auth_registration,
                    schema_version,
                    tags,
                    title,
                    types,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ActionPlatformCatalogBundleAttributesVisitor)
    }
}
