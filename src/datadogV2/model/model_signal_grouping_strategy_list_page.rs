// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Number-based pagination metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategyListPage {
    /// The first available page number.
    #[serde(rename = "first_number")]
    pub first_number: i64,
    /// The last page number.
    #[serde(rename = "last_number")]
    pub last_number: i64,
    /// The next page number, or null on the last page.
    #[serialize_always]
    #[serde(rename = "next_number")]
    pub next_number: Option<i64>,
    /// The current zero-indexed page number.
    #[serde(rename = "number")]
    pub number: i64,
    /// The previous page number, or null on the first page.
    #[serialize_always]
    #[serde(rename = "prev_number")]
    pub prev_number: Option<i64>,
    /// The requested page size.
    #[serde(rename = "size")]
    pub size: i64,
    /// The total number of matching strategies.
    #[serde(rename = "total")]
    pub total: i64,
    /// The pagination style.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::SignalGroupingStrategyListPageType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategyListPage {
    pub fn new(
        first_number: i64,
        last_number: i64,
        next_number: Option<i64>,
        number: i64,
        prev_number: Option<i64>,
        size: i64,
        total: i64,
        type_: crate::datadogV2::model::SignalGroupingStrategyListPageType,
    ) -> SignalGroupingStrategyListPage {
        SignalGroupingStrategyListPage {
            first_number,
            last_number,
            next_number,
            number,
            prev_number,
            size,
            total,
            type_,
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

impl<'de> Deserialize<'de> for SignalGroupingStrategyListPage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategyListPageVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategyListPageVisitor {
            type Value = SignalGroupingStrategyListPage;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut first_number: Option<i64> = None;
                let mut last_number: Option<i64> = None;
                let mut next_number: Option<Option<i64>> = None;
                let mut number: Option<i64> = None;
                let mut prev_number: Option<Option<i64>> = None;
                let mut size: Option<i64> = None;
                let mut total: Option<i64> = None;
                let mut type_: Option<crate::datadogV2::model::SignalGroupingStrategyListPageType> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "first_number" => {
                            first_number =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_number" => {
                            last_number =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "next_number" => {
                            next_number =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "number" => {
                            number = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "prev_number" => {
                            prev_number =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "size" => {
                            size = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total" => {
                            total = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::SignalGroupingStrategyListPageType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let first_number =
                    first_number.ok_or_else(|| M::Error::missing_field("first_number"))?;
                let last_number =
                    last_number.ok_or_else(|| M::Error::missing_field("last_number"))?;
                let next_number =
                    next_number.ok_or_else(|| M::Error::missing_field("next_number"))?;
                let number = number.ok_or_else(|| M::Error::missing_field("number"))?;
                let prev_number =
                    prev_number.ok_or_else(|| M::Error::missing_field("prev_number"))?;
                let size = size.ok_or_else(|| M::Error::missing_field("size"))?;
                let total = total.ok_or_else(|| M::Error::missing_field("total"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = SignalGroupingStrategyListPage {
                    first_number,
                    last_number,
                    next_number,
                    number,
                    prev_number,
                    size,
                    total,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategyListPageVisitor)
    }
}
