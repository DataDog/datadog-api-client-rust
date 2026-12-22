// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A value extracted from security signals to group them.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategySpecKeyPart {
    /// The key part name used in `condition`. Use up to 32 letters, digits, and underscores, starting with a letter or an underscore. Names are case-insensitive and cannot be `and`, `or`, or `not`.
    #[serde(rename = "name")]
    pub name: String,
    /// Security signal attributes checked, in order, to resolve the value. Each one is an attribute path you can query, such as `@usr.id` or `host`.
    #[serde(rename = "source_attributes")]
    pub source_attributes: Vec<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategySpecKeyPart {
    pub fn new(name: String, source_attributes: Vec<String>) -> SignalGroupingStrategySpecKeyPart {
        SignalGroupingStrategySpecKeyPart {
            name,
            source_attributes,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for SignalGroupingStrategySpecKeyPart {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategySpecKeyPartVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategySpecKeyPartVisitor {
            type Value = SignalGroupingStrategySpecKeyPart;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut name: Option<String> = None;
                let mut source_attributes: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_attributes" => {
                            source_attributes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let source_attributes = source_attributes
                    .ok_or_else(|| M::Error::missing_field("source_attributes"))?;

                let content = SignalGroupingStrategySpecKeyPart {
                    name,
                    source_attributes,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategySpecKeyPartVisitor)
    }
}
