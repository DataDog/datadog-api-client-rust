// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Geomap View Custom Extent.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GeomapViewCustomExtent {
    /// Custom extent.
    #[serde(rename = "custom_extent")]
    pub custom_extent: Vec<f64>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GeomapViewCustomExtent {
    pub fn new(custom_extent: Vec<f64>) -> GeomapViewCustomExtent {
        GeomapViewCustomExtent {
            custom_extent,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for GeomapViewCustomExtent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GeomapViewCustomExtentVisitor;
        impl<'a> Visitor<'a> for GeomapViewCustomExtentVisitor {
            type Value = GeomapViewCustomExtent;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut custom_extent: Option<Vec<f64>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "custom_extent" => {
                            custom_extent =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let custom_extent =
                    custom_extent.ok_or_else(|| M::Error::missing_field("custom_extent"))?;

                let content = GeomapViewCustomExtent {
                    custom_extent,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GeomapViewCustomExtentVisitor)
    }
}
