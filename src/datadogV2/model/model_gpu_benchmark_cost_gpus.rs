// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// One role's GPUs and their price.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkCostGpus {
    /// Number of GPUs.
    #[serde(rename = "count")]
    pub count: i64,
    /// Cloud instance type that Cloud Cost Management's catalog priced. Unset for other prices.
    #[serde(rename = "instance_type")]
    pub instance_type: Option<String>,
    /// GPU model. Unset when nothing names it.
    #[serde(rename = "model")]
    pub model: Option<String>,
    /// Cloud region that Cloud Cost Management's catalog priced the instance in. Unset for other prices.
    #[serde(rename = "region")]
    pub region: Option<String>,
    /// Role of the workers. Unset for the GPUs the benchmark declares.
    #[serde(rename = "role")]
    pub role: Option<String>,
    /// Price of one GPU per hour, in US dollars.
    #[serde(rename = "usd_per_gpu_hour")]
    pub usd_per_gpu_hour: f64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkCostGpus {
    pub fn new(count: i64, usd_per_gpu_hour: f64) -> GpuBenchmarkCostGpus {
        GpuBenchmarkCostGpus {
            count,
            instance_type: None,
            model: None,
            region: None,
            role: None,
            usd_per_gpu_hour,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn instance_type(mut self, value: String) -> Self {
        self.instance_type = Some(value);
        self
    }

    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }

    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }

    pub fn role(mut self, value: String) -> Self {
        self.role = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkCostGpus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkCostGpusVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkCostGpusVisitor {
            type Value = GpuBenchmarkCostGpus;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut count: Option<i64> = None;
                let mut instance_type: Option<String> = None;
                let mut model: Option<String> = None;
                let mut region: Option<String> = None;
                let mut role: Option<String> = None;
                let mut usd_per_gpu_hour: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "instance_type" => {
                            if v.is_null() {
                                continue;
                            }
                            instance_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model" => {
                            if v.is_null() {
                                continue;
                            }
                            model = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "region" => {
                            if v.is_null() {
                                continue;
                            }
                            region = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "role" => {
                            if v.is_null() {
                                continue;
                            }
                            role = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "usd_per_gpu_hour" => {
                            usd_per_gpu_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;
                let usd_per_gpu_hour =
                    usd_per_gpu_hour.ok_or_else(|| M::Error::missing_field("usd_per_gpu_hour"))?;

                let content = GpuBenchmarkCostGpus {
                    count,
                    instance_type,
                    model,
                    region,
                    role,
                    usd_per_gpu_hour,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkCostGpusVisitor)
    }
}
