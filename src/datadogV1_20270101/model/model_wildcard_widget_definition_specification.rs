// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Wildcard Widget Definition Specification.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WildcardWidgetDefinitionSpecification {
    /// Vega or Vega-Lite specification JSON object.
    #[serde(rename = "contents")]
    pub contents: std::collections::BTreeMap<String, serde_json::Value>,
    /// Specification format for a Wildcard widget (`vega` or `vega-lite`).
    /// - `vega-lite` is concise and recommended for most visualizations.
    /// - `vega` provides lower-level grammar control.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::WildcardSpecificationType,
    /// Version.
    #[serde(rename = "version")]
    pub version: Option<String>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl WildcardWidgetDefinitionSpecification {
    pub fn new(
        contents: std::collections::BTreeMap<String, serde_json::Value>,
        type_: crate::datadogV1_20270101::model::WildcardSpecificationType,
    ) -> WildcardWidgetDefinitionSpecification {
        WildcardWidgetDefinitionSpecification {
            contents,
            type_,
            version: None,
            _unparsed: false,
        }
    }

    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for WildcardWidgetDefinitionSpecification {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct WildcardWidgetDefinitionSpecificationVisitor;
        impl<'a> Visitor<'a> for WildcardWidgetDefinitionSpecificationVisitor {
            type Value = WildcardWidgetDefinitionSpecification;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut contents: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut type_: Option<crate::datadogV1_20270101::model::WildcardSpecificationType> =
                    None;
                let mut version: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "contents" => {
                            contents = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::WildcardSpecificationType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "version" => {
                            if v.is_null() {
                                continue;
                            }
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let contents = contents.ok_or_else(|| M::Error::missing_field("contents"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = WildcardWidgetDefinitionSpecification {
                    contents,
                    type_,
                    version,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(WildcardWidgetDefinitionSpecificationVisitor)
    }
}
