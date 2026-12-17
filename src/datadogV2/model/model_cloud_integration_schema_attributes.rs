// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a cloud integration schema.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CloudIntegrationSchemaAttributes {
    /// Draft-07 JSON schema driving validation and UI forms for the integration's settings and secrets.
    #[serde(rename = "schema")]
    pub schema: std::collections::BTreeMap<String, serde_json::Value>,
    /// Numeric source type ID of the integration, for ecosystem interop.
    #[serde(rename = "source_type_id")]
    pub source_type_id: Option<i32>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CloudIntegrationSchemaAttributes {
    pub fn new(
        schema: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> CloudIntegrationSchemaAttributes {
        CloudIntegrationSchemaAttributes {
            schema,
            source_type_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn source_type_id(mut self, value: i32) -> Self {
        self.source_type_id = Some(value);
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

impl<'de> Deserialize<'de> for CloudIntegrationSchemaAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CloudIntegrationSchemaAttributesVisitor;
        impl<'a> Visitor<'a> for CloudIntegrationSchemaAttributesVisitor {
            type Value = CloudIntegrationSchemaAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut schema: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut source_type_id: Option<i32> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "schema" => {
                            schema = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_type_id" => {
                            if v.is_null() {
                                continue;
                            }
                            source_type_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let schema = schema.ok_or_else(|| M::Error::missing_field("schema"))?;

                let content = CloudIntegrationSchemaAttributes {
                    schema,
                    source_type_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CloudIntegrationSchemaAttributesVisitor)
    }
}
