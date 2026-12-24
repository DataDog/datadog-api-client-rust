// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Mappings from results to nodes.
///
/// A result is a table; each row feeds data to one node.
///
///     +-----------+
///     | title     |
///     | subtitle  |
///     +-----------|
///     | values[0] |
///     | values[1] |
///     | ...       |
///     +-----------+
///
/// Each 'dimension' of the projection is one of these slots in the node. (There
/// is also an 'id' dimension, to join nodes across requests.)
///
/// Each 'column' is the data column that feeds it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CustomTopologyMapProjection {
    /// Dimensions.
    #[serde(rename = "dimensions")]
    pub dimensions:
        Vec<crate::datadogV1_20270101::model::CustomTopologyMapProjectionDimensionsItem>,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::CustomTopologyMapProjectionType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CustomTopologyMapProjection {
    pub fn new(
        dimensions: Vec<
            crate::datadogV1_20270101::model::CustomTopologyMapProjectionDimensionsItem,
        >,
        type_: crate::datadogV1_20270101::model::CustomTopologyMapProjectionType,
    ) -> CustomTopologyMapProjection {
        CustomTopologyMapProjection {
            dimensions,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for CustomTopologyMapProjection {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CustomTopologyMapProjectionVisitor;
        impl<'a> Visitor<'a> for CustomTopologyMapProjectionVisitor {
            type Value = CustomTopologyMapProjection;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut dimensions: Option<
                    Vec<
                        crate::datadogV1_20270101::model::CustomTopologyMapProjectionDimensionsItem,
                    >,
                > = None;
                let mut type_: Option<
                    crate::datadogV1_20270101::model::CustomTopologyMapProjectionType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "dimensions" => {
                            dimensions = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::CustomTopologyMapProjectionType::UnparsedObject(_type_) => {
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
                let dimensions = dimensions.ok_or_else(|| M::Error::missing_field("dimensions"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = CustomTopologyMapProjection {
                    dimensions,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CustomTopologyMapProjectionVisitor)
    }
}
