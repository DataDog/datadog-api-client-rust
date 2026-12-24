// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Sorting configuration for the results.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NetworkSankeyQuerySort {
    /// Field.
    #[serde(rename = "field")]
    pub field: String,
    /// Network Sankey Query Sort Order.
    #[serde(rename = "order")]
    pub order: crate::datadogV1_20270101::model::NetworkSankeyQuerySortOrder,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl NetworkSankeyQuerySort {
    pub fn new(
        field: String,
        order: crate::datadogV1_20270101::model::NetworkSankeyQuerySortOrder,
    ) -> NetworkSankeyQuerySort {
        NetworkSankeyQuerySort {
            field,
            order,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for NetworkSankeyQuerySort {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct NetworkSankeyQuerySortVisitor;
        impl<'a> Visitor<'a> for NetworkSankeyQuerySortVisitor {
            type Value = NetworkSankeyQuerySort;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut field: Option<String> = None;
                let mut order: Option<
                    crate::datadogV1_20270101::model::NetworkSankeyQuerySortOrder,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "field" => {
                            field = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "order" => {
                            order = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _order) = order {
                                match _order {
                                    crate::datadogV1_20270101::model::NetworkSankeyQuerySortOrder::UnparsedObject(_order) => {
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
                let field = field.ok_or_else(|| M::Error::missing_field("field"))?;
                let order = order.ok_or_else(|| M::Error::missing_field("order"))?;

                let content = NetworkSankeyQuerySort {
                    field,
                    order,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(NetworkSankeyQuerySortVisitor)
    }
}
