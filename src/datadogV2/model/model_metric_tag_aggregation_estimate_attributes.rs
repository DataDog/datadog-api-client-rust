// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a tag aggregation estimate. Cardinalities are Ingested timeseries, without the distribution multiplier.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationEstimateAttributes {
    /// Ingested cardinality over the last hour. Null unless `status` is `ok`.
    #[serialize_always]
    #[serde(rename = "current_ingested_cardinality")]
    pub current_ingested_cardinality: Option<i64>,
    /// End of the window the estimate is based on. Only set when `status` is `ok`.
    #[serde(rename = "estimated_at")]
    pub estimated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Estimated Ingested cardinality once the Agent aggregates the metric. Null unless `status` is `ok`.
    #[serialize_always]
    #[serde(rename = "estimated_ingested_cardinality")]
    pub estimated_ingested_cardinality: Option<i64>,
    /// Estimated reduction: 1 minus estimated over current Ingested cardinality, between 0 and 1. Null unless `status` is `ok`.
    #[serialize_always]
    #[serde(rename = "estimated_reduction_ratio")]
    pub estimated_reduction_ratio: Option<f64>,
    /// Whether `tags` is an exclude list instead of an include list.
    #[serde(rename = "exclude_tags_mode")]
    pub exclude_tags_mode: bool,
    /// Metric type.
    #[serde(rename = "metric_type")]
    pub metric_type: Option<String>,
    /// Why an estimate was or wasn't computed. Only `ok` carries cardinalities.
    /// - `unsupported_metric_type`: Agent-side tag aggregation only applies to distributions and rates.
    /// - `no_tag_configuration`: the metric has no tag configuration, or an empty exclude list, so there is nothing to aggregate away.
    /// - `recently_configured`: the tag configuration changed inside the estimation window.
    /// - `no_ingested_volume`: the metric reported no Ingested cardinality over the last hour.
    /// - `no_cardinality_data`: the estimator had no data for the metric over the estimation window.
    /// - `metric_not_found`: the metric doesn't exist.
    /// - `error`: the estimate failed or didn't finish in time; retrying may succeed.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::MetricTagAggregationEstimateStatus,
    /// Tags of the metric's tag configuration that the Agent aggregates down to. The Agent always keeps `host`.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationEstimateAttributes {
    pub fn new(
        current_ingested_cardinality: Option<i64>,
        estimated_ingested_cardinality: Option<i64>,
        estimated_reduction_ratio: Option<f64>,
        exclude_tags_mode: bool,
        status: crate::datadogV2::model::MetricTagAggregationEstimateStatus,
        tags: Vec<String>,
    ) -> MetricTagAggregationEstimateAttributes {
        MetricTagAggregationEstimateAttributes {
            current_ingested_cardinality,
            estimated_at: None,
            estimated_ingested_cardinality,
            estimated_reduction_ratio,
            exclude_tags_mode,
            metric_type: None,
            status,
            tags,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn estimated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.estimated_at = Some(value);
        self
    }

    pub fn metric_type(mut self, value: String) -> Self {
        self.metric_type = Some(value);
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

impl<'de> Deserialize<'de> for MetricTagAggregationEstimateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationEstimateAttributesVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationEstimateAttributesVisitor {
            type Value = MetricTagAggregationEstimateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut current_ingested_cardinality: Option<Option<i64>> = None;
                let mut estimated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut estimated_ingested_cardinality: Option<Option<i64>> = None;
                let mut estimated_reduction_ratio: Option<Option<f64>> = None;
                let mut exclude_tags_mode: Option<bool> = None;
                let mut metric_type: Option<String> = None;
                let mut status: Option<
                    crate::datadogV2::model::MetricTagAggregationEstimateStatus,
                > = None;
                let mut tags: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "current_ingested_cardinality" => {
                            current_ingested_cardinality =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "estimated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            estimated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "estimated_ingested_cardinality" => {
                            estimated_ingested_cardinality =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "estimated_reduction_ratio" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            estimated_reduction_ratio =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "exclude_tags_mode" => {
                            exclude_tags_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metric_type" => {
                            if v.is_null() {
                                continue;
                            }
                            metric_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::MetricTagAggregationEstimateStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let current_ingested_cardinality = current_ingested_cardinality
                    .ok_or_else(|| M::Error::missing_field("current_ingested_cardinality"))?;
                let estimated_ingested_cardinality = estimated_ingested_cardinality
                    .ok_or_else(|| M::Error::missing_field("estimated_ingested_cardinality"))?;
                let estimated_reduction_ratio = estimated_reduction_ratio
                    .ok_or_else(|| M::Error::missing_field("estimated_reduction_ratio"))?;
                let exclude_tags_mode = exclude_tags_mode
                    .ok_or_else(|| M::Error::missing_field("exclude_tags_mode"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;

                let content = MetricTagAggregationEstimateAttributes {
                    current_ingested_cardinality,
                    estimated_at,
                    estimated_ingested_cardinality,
                    estimated_reduction_ratio,
                    exclude_tags_mode,
                    metric_type,
                    status,
                    tags,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationEstimateAttributesVisitor)
    }
}
