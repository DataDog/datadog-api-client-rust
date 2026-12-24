// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Aggregation computation configuration.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UserJourneyFunnelQueryCompute {
    /// User Journey Funnel Query Compute Aggregation.
    #[serde(rename = "aggregation")]
    pub aggregation: crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeAggregation,
    /// User Journey Funnel Query Compute Metric.
    #[serde(rename = "metric")]
    pub metric: crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeMetric,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl UserJourneyFunnelQueryCompute {
    pub fn new(
        aggregation: crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeAggregation,
        metric: crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeMetric,
    ) -> UserJourneyFunnelQueryCompute {
        UserJourneyFunnelQueryCompute {
            aggregation,
            metric,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for UserJourneyFunnelQueryCompute {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct UserJourneyFunnelQueryComputeVisitor;
        impl<'a> Visitor<'a> for UserJourneyFunnelQueryComputeVisitor {
            type Value = UserJourneyFunnelQueryCompute;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut aggregation: Option<
                    crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeAggregation,
                > = None;
                let mut metric: Option<
                    crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeMetric,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "aggregation" => {
                            aggregation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _aggregation) = aggregation {
                                match _aggregation {
                                    crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeAggregation::UnparsedObject(_aggregation) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "metric" => {
                            metric = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _metric) = metric {
                                match _metric {
                                    crate::datadogV1_20270101::model::UserJourneyFunnelQueryComputeMetric::UnparsedObject(_metric) => {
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
                let aggregation =
                    aggregation.ok_or_else(|| M::Error::missing_field("aggregation"))?;
                let metric = metric.ok_or_else(|| M::Error::missing_field("metric"))?;

                let content = UserJourneyFunnelQueryCompute {
                    aggregation,
                    metric,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(UserJourneyFunnelQueryComputeVisitor)
    }
}
