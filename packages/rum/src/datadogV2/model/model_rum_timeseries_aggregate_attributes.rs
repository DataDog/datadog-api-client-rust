// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Aggregations for the requested session timeseries.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RUMTimeseriesAggregateAttributes {
    /// Aggregation results keyed by value column name.
    #[serde(rename = "aggregations")]
    pub aggregations:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, Option<f64>>>,
    /// Number of timestamps included in the aggregation window.
    #[serde(rename = "count")]
    pub count: i64,
    /// Requested timeseries name.
    #[serde(rename = "name")]
    pub name: String,
    /// Stored timeseries schema (`object-v2`).
    #[serde(rename = "schema")]
    pub schema: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RUMTimeseriesAggregateAttributes {
    pub fn new(
        aggregations: std::collections::BTreeMap<
            String,
            std::collections::BTreeMap<String, Option<f64>>,
        >,
        count: i64,
        name: String,
        schema: String,
    ) -> RUMTimeseriesAggregateAttributes {
        RUMTimeseriesAggregateAttributes {
            aggregations,
            count,
            name,
            schema,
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

impl<'de> Deserialize<'de> for RUMTimeseriesAggregateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RUMTimeseriesAggregateAttributesVisitor;
        impl<'a> Visitor<'a> for RUMTimeseriesAggregateAttributesVisitor {
            type Value = RUMTimeseriesAggregateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut aggregations: Option<
                    std::collections::BTreeMap<
                        String,
                        std::collections::BTreeMap<String, Option<f64>>,
                    >,
                > = None;
                let mut count: Option<i64> = None;
                let mut name: Option<String> = None;
                let mut schema: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "aggregations" => {
                            aggregations =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "schema" => {
                            schema = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let aggregations =
                    aggregations.ok_or_else(|| M::Error::missing_field("aggregations"))?;
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let schema = schema.ok_or_else(|| M::Error::missing_field("schema"))?;

                let content = RUMTimeseriesAggregateAttributes {
                    aggregations,
                    count,
                    name,
                    schema,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RUMTimeseriesAggregateAttributesVisitor)
    }
}
