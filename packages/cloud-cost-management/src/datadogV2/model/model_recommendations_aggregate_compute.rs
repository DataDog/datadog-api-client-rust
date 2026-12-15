// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A value to compute for each bucket.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsAggregateCompute {
    /// Aggregation to compute. `cardinality` counts distinct values; `pc75` to `pc99` are percentiles.
    #[serde(rename = "aggregation")]
    pub aggregation: crate::datadogV2::model::RecommendationsAggregateFunction,
    /// Field to aggregate, for example `@potential_daily_savings`. Required for every aggregation except
    /// `count`, where it can be omitted or set to `*` to count recommendations. Use `cardinality` of `@id`
    /// to count distinct recommendations across generations.
    #[serde(rename = "expression")]
    pub expression: Option<String>,
    /// Width of each timeseries point, a whole number of days from `1d` to `3650d`, such as `1d` or `7d`.
    /// Defaults to `1d`, where each point is one generation. A longer interval aggregates every generation
    /// it covers. A timeseries can have at most 100 points, and all timeseries computes in a request must
    /// use the same interval.
    #[serde(rename = "interval")]
    pub interval: Option<String>,
    /// Name of the compute in each bucket's `computes`. Defaults to `c` followed by the index of the
    /// compute (`c0`, `c1`). Names must be unique.
    #[serde(rename = "output")]
    pub output: Option<String>,
    /// `total` returns one value per bucket. `timeseries` returns one point per `interval`. Defaults to
    /// `timeseries` when the time range holds more than one generation or `interval` is set, and to
    /// `total` otherwise.
    #[serde(rename = "type")]
    pub type_: Option<crate::datadogV2::model::RecommendationsAggregateComputeType>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsAggregateCompute {
    pub fn new(
        aggregation: crate::datadogV2::model::RecommendationsAggregateFunction,
    ) -> RecommendationsAggregateCompute {
        RecommendationsAggregateCompute {
            aggregation,
            expression: None,
            interval: None,
            output: None,
            type_: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn expression(mut self, value: String) -> Self {
        self.expression = Some(value);
        self
    }

    pub fn interval(mut self, value: String) -> Self {
        self.interval = Some(value);
        self
    }

    pub fn output(mut self, value: String) -> Self {
        self.output = Some(value);
        self
    }

    pub fn type_(
        mut self,
        value: crate::datadogV2::model::RecommendationsAggregateComputeType,
    ) -> Self {
        self.type_ = Some(value);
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

impl<'de> Deserialize<'de> for RecommendationsAggregateCompute {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsAggregateComputeVisitor;
        impl<'a> Visitor<'a> for RecommendationsAggregateComputeVisitor {
            type Value = RecommendationsAggregateCompute;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut aggregation: Option<
                    crate::datadogV2::model::RecommendationsAggregateFunction,
                > = None;
                let mut expression: Option<String> = None;
                let mut interval: Option<String> = None;
                let mut output: Option<String> = None;
                let mut type_: Option<
                    crate::datadogV2::model::RecommendationsAggregateComputeType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "aggregation" => {
                            aggregation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _aggregation) = aggregation {
                                match _aggregation {
                                    crate::datadogV2::model::RecommendationsAggregateFunction::UnparsedObject(_aggregation) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "expression" => {
                            if v.is_null() {
                                continue;
                            }
                            expression = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "interval" => {
                            if v.is_null() {
                                continue;
                            }
                            interval = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "output" => {
                            if v.is_null() {
                                continue;
                            }
                            output = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            if v.is_null() {
                                continue;
                            }
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::RecommendationsAggregateComputeType::UnparsedObject(_type_) => {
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
                let aggregation =
                    aggregation.ok_or_else(|| M::Error::missing_field("aggregation"))?;

                let content = RecommendationsAggregateCompute {
                    aggregation,
                    expression,
                    interval,
                    output,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RecommendationsAggregateComputeVisitor)
    }
}
