// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Title/subtitle column of a table containing nodes.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CustomTopologyMapInlineNodeStringColumn {
    /// Column ID. Must be unique across the whole data table.
    ///
    /// - 'title': bolded text at the top of the node.
    /// - 'subtitle': smaller text directly below the title.
    #[serde(rename = "id")]
    pub id: crate::datadogV1_20270101::model::CustomTopologyMapInlineNodeStringColumnId,
    /// String column kind discriminator for custom topology map columns.
    #[serde(rename = "kind")]
    pub kind: crate::datadogV1_20270101::model::CustomTopologyMapInlineStringColumnKind,
    /// Text to put in nodes.
    ///
    /// When null:
    ///
    /// - 'title': the node's title is its 'id'
    /// - 'subtitle': the node has no subtitle
    #[serde(rename = "values")]
    pub values: Vec<Option<String>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CustomTopologyMapInlineNodeStringColumn {
    pub fn new(
        id: crate::datadogV1_20270101::model::CustomTopologyMapInlineNodeStringColumnId,
        kind: crate::datadogV1_20270101::model::CustomTopologyMapInlineStringColumnKind,
        values: Vec<Option<String>>,
    ) -> CustomTopologyMapInlineNodeStringColumn {
        CustomTopologyMapInlineNodeStringColumn {
            id,
            kind,
            values,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for CustomTopologyMapInlineNodeStringColumn {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CustomTopologyMapInlineNodeStringColumnVisitor;
        impl<'a> Visitor<'a> for CustomTopologyMapInlineNodeStringColumnVisitor {
            type Value = CustomTopologyMapInlineNodeStringColumn;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut id: Option<
                    crate::datadogV1_20270101::model::CustomTopologyMapInlineNodeStringColumnId,
                > = None;
                let mut kind: Option<
                    crate::datadogV1_20270101::model::CustomTopologyMapInlineStringColumnKind,
                > = None;
                let mut values: Option<Vec<Option<String>>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _id) = id {
                                match _id {
                                    crate::datadogV1_20270101::model::CustomTopologyMapInlineNodeStringColumnId::UnparsedObject(_id) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _kind) = kind {
                                match _kind {
                                    crate::datadogV1_20270101::model::CustomTopologyMapInlineStringColumnKind::UnparsedObject(_kind) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "values" => {
                            values = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;
                let values = values.ok_or_else(|| M::Error::missing_field("values"))?;

                let content = CustomTopologyMapInlineNodeStringColumn {
                    id,
                    kind,
                    values,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CustomTopologyMapInlineNodeStringColumnVisitor)
    }
}
