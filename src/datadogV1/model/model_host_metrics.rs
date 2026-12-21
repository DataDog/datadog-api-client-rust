// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Host Metrics collected.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HostMetrics {
    /// The percent of CPU used (everything but idle).
    #[serde(rename = "cpu", default, with = "::serde_with::rust::double_option")]
    pub cpu: Option<Option<f64>>,
    /// The percent of CPU spent waiting on the IO (not reported for all platforms).
    #[serde(rename = "iowait", default, with = "::serde_with::rust::double_option")]
    pub iowait: Option<Option<f64>>,
    /// The system load over the last 15 minutes.
    #[serde(rename = "load", default, with = "::serde_with::rust::double_option")]
    pub load: Option<Option<f64>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl HostMetrics {
    pub fn new() -> HostMetrics {
        HostMetrics {
            cpu: None,
            iowait: None,
            load: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn cpu(mut self, value: Option<f64>) -> Self {
        self.cpu = Some(value);
        self
    }

    pub fn iowait(mut self, value: Option<f64>) -> Self {
        self.iowait = Some(value);
        self
    }

    pub fn load(mut self, value: Option<f64>) -> Self {
        self.load = Some(value);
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

impl Default for HostMetrics {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for HostMetrics {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HostMetricsVisitor;
        impl<'a> Visitor<'a> for HostMetricsVisitor {
            type Value = HostMetrics;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cpu: Option<Option<f64>> = None;
                let mut iowait: Option<Option<f64>> = None;
                let mut load: Option<Option<f64>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cpu" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            cpu = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "iowait" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            iowait = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "load" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            load = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = HostMetrics {
                    cpu,
                    iowait,
                    load,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(HostMetricsVisitor)
    }
}
