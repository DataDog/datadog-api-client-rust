// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Issue Stream Sort.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueStreamSort {
    /// Issue Stream Ordering Key.
    #[serde(rename = "column")]
    pub column: crate::datadogV1_20270101::model::IssueStreamOrderingKey,
    /// Issue Stream Sort Order.
    #[serde(rename = "order")]
    pub order: crate::datadogV1_20270101::model::IssueStreamSortOrder,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueStreamSort {
    pub fn new(
        column: crate::datadogV1_20270101::model::IssueStreamOrderingKey,
        order: crate::datadogV1_20270101::model::IssueStreamSortOrder,
    ) -> IssueStreamSort {
        IssueStreamSort {
            column,
            order,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for IssueStreamSort {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueStreamSortVisitor;
        impl<'a> Visitor<'a> for IssueStreamSortVisitor {
            type Value = IssueStreamSort;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut column: Option<crate::datadogV1_20270101::model::IssueStreamOrderingKey> =
                    None;
                let mut order: Option<crate::datadogV1_20270101::model::IssueStreamSortOrder> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "column" => {
                            column = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _column) = column {
                                match _column {
                                    crate::datadogV1_20270101::model::IssueStreamOrderingKey::UnparsedObject(_column) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "order" => {
                            order = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _order) = order {
                                match _order {
                                    crate::datadogV1_20270101::model::IssueStreamSortOrder::UnparsedObject(_order) => {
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
                let column = column.ok_or_else(|| M::Error::missing_field("column"))?;
                let order = order.ok_or_else(|| M::Error::missing_field("order"))?;

                let content = IssueStreamSort {
                    column,
                    order,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueStreamSortVisitor)
    }
}
