// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Targets a path between two steps in a funnel analysis for FormulaGraphQuery `compute` or `group_by`.
/// Only used for user journey at the moment
/// Example: For funnel analysis compute the drop-off rate between the "Add to Cart" step (start) and the "Checkout" step (end)
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GraphTargetPath {
    /// End.
    #[serde(rename = "end")]
    pub end: Option<String>,
    /// Start.
    #[serde(rename = "start")]
    pub start: String,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::GraphTargetPathType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GraphTargetPath {
    pub fn new(
        start: String,
        type_: crate::datadogV1_20270101::model::GraphTargetPathType,
    ) -> GraphTargetPath {
        GraphTargetPath {
            end: None,
            start,
            type_,
            _unparsed: false,
        }
    }

    pub fn end(mut self, value: String) -> Self {
        self.end = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for GraphTargetPath {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GraphTargetPathVisitor;
        impl<'a> Visitor<'a> for GraphTargetPathVisitor {
            type Value = GraphTargetPath;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut end: Option<String> = None;
                let mut start: Option<String> = None;
                let mut type_: Option<crate::datadogV1_20270101::model::GraphTargetPathType> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "end" => {
                            if v.is_null() {
                                continue;
                            }
                            end = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "start" => {
                            start = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::GraphTargetPathType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let start = start.ok_or_else(|| M::Error::missing_field("start"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = GraphTargetPath {
                    end,
                    start,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GraphTargetPathVisitor)
    }
}
