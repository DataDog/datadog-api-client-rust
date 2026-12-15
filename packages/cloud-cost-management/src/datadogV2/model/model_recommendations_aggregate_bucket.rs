// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The computes of one group of recommendations.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsAggregateBucket {
    /// The bucket's value for each `group_by` field, keyed by the `expression` as written in the request.
    #[serde(rename = "by")]
    pub by: std::collections::BTreeMap<String, String>,
    /// The bucket's value for each compute, keyed by `output`. A compute with no value in the bucket is left
    /// out.
    #[serde(rename = "computes")]
    pub computes: std::collections::BTreeMap<
        String,
        crate::datadogV2::model::RecommendationsAggregateBucketValue,
    >,
    /// ISO 4217 currency code of the bucket's monetary computes. Present only when the request has a
    /// monetary compute. Empty for recommendations recorded without a currency. A `__TOTAL__` bucket
    /// has the currency only when the other buckets have exactly one non-empty currency; with more,
    /// it has none, and its monetary computes are left out.
    #[serde(rename = "currency")]
    pub currency: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsAggregateBucket {
    pub fn new(
        by: std::collections::BTreeMap<String, String>,
        computes: std::collections::BTreeMap<
            String,
            crate::datadogV2::model::RecommendationsAggregateBucketValue,
        >,
    ) -> RecommendationsAggregateBucket {
        RecommendationsAggregateBucket {
            by,
            computes,
            currency: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn currency(mut self, value: String) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for RecommendationsAggregateBucket {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsAggregateBucketVisitor;
        impl<'a> Visitor<'a> for RecommendationsAggregateBucketVisitor {
            type Value = RecommendationsAggregateBucket;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut by: Option<std::collections::BTreeMap<String, String>> = None;
                let mut computes: Option<
                    std::collections::BTreeMap<
                        String,
                        crate::datadogV2::model::RecommendationsAggregateBucketValue,
                    >,
                > = None;
                let mut currency: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "by" => {
                            by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "computes" => {
                            computes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "currency" => {
                            if v.is_null() {
                                continue;
                            }
                            currency = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let by = by.ok_or_else(|| M::Error::missing_field("by"))?;
                let computes = computes.ok_or_else(|| M::Error::missing_field("computes"))?;

                let content = RecommendationsAggregateBucket {
                    by,
                    computes,
                    currency,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RecommendationsAggregateBucketVisitor)
    }
}
