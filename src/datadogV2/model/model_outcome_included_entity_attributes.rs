// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an entity.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OutcomeIncludedEntityAttributes {
    /// The API version of the entity definition.
    #[serde(rename = "definition_api_version")]
    pub definition_api_version: Option<String>,
    /// How the entity definition was ingested.
    #[serde(rename = "definition_ingestion_source")]
    pub definition_ingestion_source: Option<String>,
    /// The display name of the entity.
    #[serde(rename = "display_name")]
    pub display_name: Option<String>,
    /// The kind of the entity.
    #[serde(rename = "kind")]
    pub kind: Option<String>,
    /// The languages of the entity.
    #[serde(rename = "languages")]
    pub languages: Option<Vec<String>>,
    /// The lifecycle of the entity.
    #[serde(rename = "lifecycle")]
    pub lifecycle: Option<String>,
    /// The name of the entity.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The namespace of the entity.
    #[serde(rename = "namespace")]
    pub namespace: Option<String>,
    /// The team that owns the entity.
    #[serde(rename = "owner")]
    pub owner: Option<String>,
    /// The tags of the entity.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// The tier of the entity.
    #[serde(rename = "tier")]
    pub tier: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OutcomeIncludedEntityAttributes {
    pub fn new() -> OutcomeIncludedEntityAttributes {
        OutcomeIncludedEntityAttributes {
            definition_api_version: None,
            definition_ingestion_source: None,
            display_name: None,
            kind: None,
            languages: None,
            lifecycle: None,
            name: None,
            namespace: None,
            owner: None,
            tags: None,
            tier: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn definition_api_version(mut self, value: String) -> Self {
        self.definition_api_version = Some(value);
        self
    }

    pub fn definition_ingestion_source(mut self, value: String) -> Self {
        self.definition_ingestion_source = Some(value);
        self
    }

    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }

    pub fn kind(mut self, value: String) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn languages(mut self, value: Vec<String>) -> Self {
        self.languages = Some(value);
        self
    }

    pub fn lifecycle(mut self, value: String) -> Self {
        self.lifecycle = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn namespace(mut self, value: String) -> Self {
        self.namespace = Some(value);
        self
    }

    pub fn owner(mut self, value: String) -> Self {
        self.owner = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn tier(mut self, value: String) -> Self {
        self.tier = Some(value);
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

impl Default for OutcomeIncludedEntityAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OutcomeIncludedEntityAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OutcomeIncludedEntityAttributesVisitor;
        impl<'a> Visitor<'a> for OutcomeIncludedEntityAttributesVisitor {
            type Value = OutcomeIncludedEntityAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut definition_api_version: Option<String> = None;
                let mut definition_ingestion_source: Option<String> = None;
                let mut display_name: Option<String> = None;
                let mut kind: Option<String> = None;
                let mut languages: Option<Vec<String>> = None;
                let mut lifecycle: Option<String> = None;
                let mut name: Option<String> = None;
                let mut namespace: Option<String> = None;
                let mut owner: Option<String> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut tier: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "definition_api_version" => {
                            if v.is_null() {
                                continue;
                            }
                            definition_api_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "definition_ingestion_source" => {
                            if v.is_null() {
                                continue;
                            }
                            definition_ingestion_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "display_name" => {
                            if v.is_null() {
                                continue;
                            }
                            display_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            if v.is_null() {
                                continue;
                            }
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "languages" => {
                            if v.is_null() {
                                continue;
                            }
                            languages = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lifecycle" => {
                            if v.is_null() {
                                continue;
                            }
                            lifecycle = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "namespace" => {
                            if v.is_null() {
                                continue;
                            }
                            namespace = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "owner" => {
                            if v.is_null() {
                                continue;
                            }
                            owner = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tier" => {
                            if v.is_null() {
                                continue;
                            }
                            tier = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = OutcomeIncludedEntityAttributes {
                    definition_api_version,
                    definition_ingestion_source,
                    display_name,
                    kind,
                    languages,
                    lifecycle,
                    name,
                    namespace,
                    owner,
                    tags,
                    tier,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OutcomeIncludedEntityAttributesVisitor)
    }
}
