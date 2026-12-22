// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MetricServerFilteringEntryType {
    METRIC_SERVER_FILTERING_METRIC_NAMES,
    METRIC_SERVER_FILTERING_PREFIXES,
    METRIC_SERVER_FILTERING_EXCEPT_PREFIXES,
    METRIC_SERVER_FILTERING_EXCEPT_METRIC_NAMES,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for MetricServerFilteringEntryType {
    fn to_string(&self) -> String {
        match self {
            Self::METRIC_SERVER_FILTERING_METRIC_NAMES => {
                String::from("metric_server_filtering_metric_names")
            }
            Self::METRIC_SERVER_FILTERING_PREFIXES => {
                String::from("metric_server_filtering_prefixes")
            }
            Self::METRIC_SERVER_FILTERING_EXCEPT_PREFIXES => {
                String::from("metric_server_filtering_except_prefixes")
            }
            Self::METRIC_SERVER_FILTERING_EXCEPT_METRIC_NAMES => {
                String::from("metric_server_filtering_except_metric_names")
            }
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for MetricServerFilteringEntryType {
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

impl<'de> Deserialize<'de> for MetricServerFilteringEntryType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "metric_server_filtering_metric_names" => Self::METRIC_SERVER_FILTERING_METRIC_NAMES,
            "metric_server_filtering_prefixes" => Self::METRIC_SERVER_FILTERING_PREFIXES,
            "metric_server_filtering_except_prefixes" => {
                Self::METRIC_SERVER_FILTERING_EXCEPT_PREFIXES
            }
            "metric_server_filtering_except_metric_names" => {
                Self::METRIC_SERVER_FILTERING_EXCEPT_METRIC_NAMES
            }
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
