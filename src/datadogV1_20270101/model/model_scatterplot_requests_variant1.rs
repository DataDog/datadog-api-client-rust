// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Scatterplot Requests Variant1.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScatterplotRequestsVariant1 {
    /// Scatterplot Backend Axis Request.
    #[serde(rename = "x")]
    pub x: crate::datadogV1_20270101::model::ScatterplotBackendAxisRequest,
    /// Scatterplot Backend Axis Request.
    #[serde(rename = "y")]
    pub y: crate::datadogV1_20270101::model::ScatterplotBackendAxisRequest,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ScatterplotRequestsVariant1 {
    pub fn new(
        x: crate::datadogV1_20270101::model::ScatterplotBackendAxisRequest,
        y: crate::datadogV1_20270101::model::ScatterplotBackendAxisRequest,
    ) -> ScatterplotRequestsVariant1 {
        ScatterplotRequestsVariant1 {
            x,
            y,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for ScatterplotRequestsVariant1 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ScatterplotRequestsVariant1Visitor;
        impl<'a> Visitor<'a> for ScatterplotRequestsVariant1Visitor {
            type Value = ScatterplotRequestsVariant1;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut x: Option<crate::datadogV1_20270101::model::ScatterplotBackendAxisRequest> =
                    None;
                let mut y: Option<crate::datadogV1_20270101::model::ScatterplotBackendAxisRequest> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "x" => {
                            x = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "y" => {
                            y = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let x = x.ok_or_else(|| M::Error::missing_field("x"))?;
                let y = y.ok_or_else(|| M::Error::missing_field("y"))?;

                let content = ScatterplotRequestsVariant1 { x, y, _unparsed };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ScatterplotRequestsVariant1Visitor)
    }
}
