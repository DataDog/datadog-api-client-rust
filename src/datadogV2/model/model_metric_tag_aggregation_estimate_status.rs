// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MetricTagAggregationEstimateStatus {
    OK,
    UNSUPPORTED_METRIC_TYPE,
    NO_TAG_CONFIGURATION,
    RECENTLY_CONFIGURED,
    NO_INGESTED_VOLUME,
    NO_CARDINALITY_DATA,
    METRIC_NOT_FOUND,
    ERROR,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for MetricTagAggregationEstimateStatus {
    fn to_string(&self) -> String {
        match self {
            Self::OK => String::from("ok"),
            Self::UNSUPPORTED_METRIC_TYPE => String::from("unsupported_metric_type"),
            Self::NO_TAG_CONFIGURATION => String::from("no_tag_configuration"),
            Self::RECENTLY_CONFIGURED => String::from("recently_configured"),
            Self::NO_INGESTED_VOLUME => String::from("no_ingested_volume"),
            Self::NO_CARDINALITY_DATA => String::from("no_cardinality_data"),
            Self::METRIC_NOT_FOUND => String::from("metric_not_found"),
            Self::ERROR => String::from("error"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for MetricTagAggregationEstimateStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::UnparsedObject(v) => v.serialize(serializer),
            _ => serializer.serialize_str(self.to_string().as_str()),
        }
    }
}

impl<'de> Deserialize<'de> for MetricTagAggregationEstimateStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "ok" => Self::OK,
            "unsupported_metric_type" => Self::UNSUPPORTED_METRIC_TYPE,
            "no_tag_configuration" => Self::NO_TAG_CONFIGURATION,
            "recently_configured" => Self::RECENTLY_CONFIGURED,
            "no_ingested_volume" => Self::NO_INGESTED_VOLUME,
            "no_cardinality_data" => Self::NO_CARDINALITY_DATA,
            "metric_not_found" => Self::METRIC_NOT_FOUND,
            "error" => Self::ERROR,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
