// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The aggregation results.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsAggregateResponseAttributes {
    /// The buckets, ordered by the first `group_by` field, then by each following field within it. Empty
    /// when no recommendation matched.
    #[serde(rename = "buckets")]
    pub buckets: Vec<crate::datadogV2::model::RecommendationsAggregateBucket>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsAggregateResponseAttributes {
    pub fn new(
        buckets: Vec<crate::datadogV2::model::RecommendationsAggregateBucket>,
    ) -> RecommendationsAggregateResponseAttributes {
        RecommendationsAggregateResponseAttributes {
            buckets,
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

impl<'de> Deserialize<'de> for RecommendationsAggregateResponseAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsAggregateResponseAttributesVisitor;
        impl<'a> Visitor<'a> for RecommendationsAggregateResponseAttributesVisitor {
            type Value = RecommendationsAggregateResponseAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut buckets: Option<
                    Vec<crate::datadogV2::model::RecommendationsAggregateBucket>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "buckets" => {
                            buckets = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let buckets = buckets.ok_or_else(|| M::Error::missing_field("buckets"))?;

                let content = RecommendationsAggregateResponseAttributes {
                    buckets,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RecommendationsAggregateResponseAttributesVisitor)
    }
}
