// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Algorithm for positioning nodes and edges.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CustomTopologyMapLayout {
    /// Custom Topology Map Layout Direction.
    #[serde(rename = "direction")]
    pub direction: crate::datadogV1_20270101::model::CustomTopologyMapLayoutDirection,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::CustomTopologyMapLayoutType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CustomTopologyMapLayout {
    pub fn new(
        direction: crate::datadogV1_20270101::model::CustomTopologyMapLayoutDirection,
        type_: crate::datadogV1_20270101::model::CustomTopologyMapLayoutType,
    ) -> CustomTopologyMapLayout {
        CustomTopologyMapLayout {
            direction,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for CustomTopologyMapLayout {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CustomTopologyMapLayoutVisitor;
        impl<'a> Visitor<'a> for CustomTopologyMapLayoutVisitor {
            type Value = CustomTopologyMapLayout;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut direction: Option<
                    crate::datadogV1_20270101::model::CustomTopologyMapLayoutDirection,
                > = None;
                let mut type_: Option<
                    crate::datadogV1_20270101::model::CustomTopologyMapLayoutType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "direction" => {
                            direction = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _direction) = direction {
                                match _direction {
                                    crate::datadogV1_20270101::model::CustomTopologyMapLayoutDirection::UnparsedObject(_direction) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::CustomTopologyMapLayoutType::UnparsedObject(_type_) => {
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
                let direction = direction.ok_or_else(|| M::Error::missing_field("direction"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = CustomTopologyMapLayout {
                    direction,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CustomTopologyMapLayoutVisitor)
    }
}
