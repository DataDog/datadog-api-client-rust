// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MonitorFormulaAndFunctionApmMetricStat {
    ERROR_RATE,
    ERRORS_PER_SECOND,
    HITS_PER_SECOND,
    APDEX,
    LATENCY_AVG,
    LATENCY_P50,
    LATENCY_P75,
    LATENCY_P90,
    LATENCY_P95,
    LATENCY_P99,
    ERRORS,
    HITS,
    LATENCY_MAX,
    LATENCY_P999,
    LATENCY_DISTRIBUTION,
    TOTAL_TIME,
    SATISFIED,
    TOLERATING,
    APDEX_TOTAL,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for MonitorFormulaAndFunctionApmMetricStat {
    fn to_string(&self) -> String {
        match self {
            Self::ERROR_RATE => String::from("error_rate"),
            Self::ERRORS_PER_SECOND => String::from("errors_per_second"),
            Self::HITS_PER_SECOND => String::from("hits_per_second"),
            Self::APDEX => String::from("apdex"),
            Self::LATENCY_AVG => String::from("latency_avg"),
            Self::LATENCY_P50 => String::from("latency_p50"),
            Self::LATENCY_P75 => String::from("latency_p75"),
            Self::LATENCY_P90 => String::from("latency_p90"),
            Self::LATENCY_P95 => String::from("latency_p95"),
            Self::LATENCY_P99 => String::from("latency_p99"),
            Self::ERRORS => String::from("errors"),
            Self::HITS => String::from("hits"),
            Self::LATENCY_MAX => String::from("latency_max"),
            Self::LATENCY_P999 => String::from("latency_p999"),
            Self::LATENCY_DISTRIBUTION => String::from("latency_distribution"),
            Self::TOTAL_TIME => String::from("total_time"),
            Self::SATISFIED => String::from("satisfied"),
            Self::TOLERATING => String::from("tolerating"),
            Self::APDEX_TOTAL => String::from("apdex_total"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for MonitorFormulaAndFunctionApmMetricStat {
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

impl<'de> Deserialize<'de> for MonitorFormulaAndFunctionApmMetricStat {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "error_rate" => Self::ERROR_RATE,
            "errors_per_second" => Self::ERRORS_PER_SECOND,
            "hits_per_second" => Self::HITS_PER_SECOND,
            "apdex" => Self::APDEX,
            "latency_avg" => Self::LATENCY_AVG,
            "latency_p50" => Self::LATENCY_P50,
            "latency_p75" => Self::LATENCY_P75,
            "latency_p90" => Self::LATENCY_P90,
            "latency_p95" => Self::LATENCY_P95,
            "latency_p99" => Self::LATENCY_P99,
            "errors" => Self::ERRORS,
            "hits" => Self::HITS,
            "latency_max" => Self::LATENCY_MAX,
            "latency_p999" => Self::LATENCY_P999,
            "latency_distribution" => Self::LATENCY_DISTRIBUTION,
            "total_time" => Self::TOTAL_TIME,
            "satisfied" => Self::SATISFIED,
            "tolerating" => Self::TOLERATING,
            "apdex_total" => Self::APDEX_TOTAL,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
