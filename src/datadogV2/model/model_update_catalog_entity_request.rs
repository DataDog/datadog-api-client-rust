// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Partial entity document. Only the fields in the request change.
/// `apiVersion`, `kind`, `metadata.name`, and `metadata.namespace` identify the entity and cannot be `null`.
/// If you omit `metadata.namespace`, it defaults to `default`. Any other field accepts `null`, which removes it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UpdateCatalogEntityRequest {
    /// The schema version of the entity to patch. It must match the stored entity.
    /// Only `v3` is supported.
    #[serde(rename = "apiVersion")]
    pub api_version: String,
    /// Datadog product fields to change. Objects merge key by key. Lists and single values are
    /// replaced as a whole.
    #[serde(
        rename = "datadog",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub datadog: Option<Option<std::collections::BTreeMap<String, serde_json::Value>>>,
    /// Custom extensions. The server replaces each extension named here as a whole and does not
    /// change the others. Use `null` to remove an extension.
    #[serde(
        rename = "extensions",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub extensions: Option<Option<std::collections::BTreeMap<String, serde_json::Value>>>,
    /// Integration fields to change. Objects merge key by key. Lists and single values are
    /// replaced as a whole.
    #[serde(
        rename = "integrations",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub integrations: Option<Option<std::collections::BTreeMap<String, serde_json::Value>>>,
    /// The kind of the entity to patch.
    #[serde(rename = "kind")]
    pub kind: String,
    /// Metadata fields to change. The `name` and `namespace` identify the entity. Other fields follow the
    /// `EntityV3Metadata` schema, but all are optional and accept `null`.
    #[serde(rename = "metadata")]
    pub metadata: crate::datadogV2::model::UpdateCatalogEntityRequestMetadata,
    /// Kind-specific fields to change. Objects merge key by key. Lists and single values are
    /// replaced as a whole.
    #[serde(rename = "spec", default, with = "::serde_with::rust::double_option")]
    pub spec: Option<Option<std::collections::BTreeMap<String, serde_json::Value>>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl UpdateCatalogEntityRequest {
    pub fn new(
        api_version: String,
        kind: String,
        metadata: crate::datadogV2::model::UpdateCatalogEntityRequestMetadata,
    ) -> UpdateCatalogEntityRequest {
        UpdateCatalogEntityRequest {
            api_version,
            datadog: None,
            extensions: None,
            integrations: None,
            kind,
            metadata,
            spec: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn datadog(
        mut self,
        value: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    ) -> Self {
        self.datadog = Some(value);
        self
    }

    pub fn extensions(
        mut self,
        value: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    ) -> Self {
        self.extensions = Some(value);
        self
    }

    pub fn integrations(
        mut self,
        value: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    ) -> Self {
        self.integrations = Some(value);
        self
    }

    pub fn spec(
        mut self,
        value: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    ) -> Self {
        self.spec = Some(value);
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

impl<'de> Deserialize<'de> for UpdateCatalogEntityRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct UpdateCatalogEntityRequestVisitor;
        impl<'a> Visitor<'a> for UpdateCatalogEntityRequestVisitor {
            type Value = UpdateCatalogEntityRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut api_version: Option<String> = None;
                let mut datadog: Option<
                    Option<std::collections::BTreeMap<String, serde_json::Value>>,
                > = None;
                let mut extensions: Option<
                    Option<std::collections::BTreeMap<String, serde_json::Value>>,
                > = None;
                let mut integrations: Option<
                    Option<std::collections::BTreeMap<String, serde_json::Value>>,
                > = None;
                let mut kind: Option<String> = None;
                let mut metadata: Option<
                    crate::datadogV2::model::UpdateCatalogEntityRequestMetadata,
                > = None;
                let mut spec: Option<
                    Option<std::collections::BTreeMap<String, serde_json::Value>>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "apiVersion" => {
                            api_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "datadog" => {
                            datadog = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "extensions" => {
                            extensions = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "integrations" => {
                            integrations =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metadata" => {
                            metadata = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "spec" => {
                            spec = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let api_version =
                    api_version.ok_or_else(|| M::Error::missing_field("api_version"))?;
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;
                let metadata = metadata.ok_or_else(|| M::Error::missing_field("metadata"))?;

                let content = UpdateCatalogEntityRequest {
                    api_version,
                    datadog,
                    extensions,
                    integrations,
                    kind,
                    metadata,
                    spec,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(UpdateCatalogEntityRequestVisitor)
    }
}
