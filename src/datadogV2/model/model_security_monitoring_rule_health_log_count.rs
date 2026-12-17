// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The log count of a field for one day.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringRuleHealthLogCount {
    /// The day the log count covers, in `YYYY-MM-DD` format.
    #[serde(rename = "coveredDate")]
    pub covered_date: String,
    /// The number of logs containing the field on that day.
    #[serde(rename = "logCount")]
    pub log_count: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringRuleHealthLogCount {
    pub fn new(covered_date: String, log_count: i64) -> SecurityMonitoringRuleHealthLogCount {
        SecurityMonitoringRuleHealthLogCount {
            covered_date,
            log_count,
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

impl<'de> Deserialize<'de> for SecurityMonitoringRuleHealthLogCount {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringRuleHealthLogCountVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringRuleHealthLogCountVisitor {
            type Value = SecurityMonitoringRuleHealthLogCount;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut covered_date: Option<String> = None;
                let mut log_count: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "coveredDate" => {
                            covered_date =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "logCount" => {
                            log_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let covered_date =
                    covered_date.ok_or_else(|| M::Error::missing_field("covered_date"))?;
                let log_count = log_count.ok_or_else(|| M::Error::missing_field("log_count"))?;

                let content = SecurityMonitoringRuleHealthLogCount {
                    covered_date,
                    log_count,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringRuleHealthLogCountVisitor)
    }
}
