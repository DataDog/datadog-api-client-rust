// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Estimated cost of the GPUs serving the run, at the run's load: every GPU of the
/// deployment as the run started (or else the benchmark's declared GPUs) counts for the
/// whole time, and input tokens, CPU, networking, storage and idle time are left out. Set
/// only when every GPU has a price: the benchmark's `gpu.hour_price_usd`, a Cloud Cost
/// Management catalog price, or a list price. Computed when the run is read, so price updates
/// apply to past runs.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkCost {
    /// The priced GPUs, by role.
    #[serde(rename = "gpus")]
    pub gpus: Vec<crate::datadogV2::model::GpuBenchmarkCostGpus>,
    /// Where the price comes from. `benchmark` is the benchmark's `gpu.hour_price_usd`;
    /// `cloud_cost_management` is Cloud Cost Management's on-demand catalog price of each GPU's
    /// instance; `list_price` is an on-demand cloud list price for the GPU model, used for at
    /// least one GPU.
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::GpuBenchmarkCostSource,
    /// Price of all the deployment's GPUs for an hour, in US dollars.
    #[serde(rename = "usd_per_hour")]
    pub usd_per_hour: f64,
    /// Cost of one million output tokens at the run's output throughput, in US dollars. Set once the run's results are recorded.
    #[serde(rename = "usd_per_million_output_tokens")]
    pub usd_per_million_output_tokens: Option<f64>,
    /// Cost of one million input and output tokens at the run's total throughput, in US dollars. Set once the run's results are recorded.
    #[serde(rename = "usd_per_million_total_tokens")]
    pub usd_per_million_total_tokens: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkCost {
    pub fn new(
        gpus: Vec<crate::datadogV2::model::GpuBenchmarkCostGpus>,
        source: crate::datadogV2::model::GpuBenchmarkCostSource,
        usd_per_hour: f64,
    ) -> GpuBenchmarkCost {
        GpuBenchmarkCost {
            gpus,
            source,
            usd_per_hour,
            usd_per_million_output_tokens: None,
            usd_per_million_total_tokens: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn usd_per_million_output_tokens(mut self, value: f64) -> Self {
        self.usd_per_million_output_tokens = Some(value);
        self
    }

    pub fn usd_per_million_total_tokens(mut self, value: f64) -> Self {
        self.usd_per_million_total_tokens = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkCost {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkCostVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkCostVisitor {
            type Value = GpuBenchmarkCost;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut gpus: Option<Vec<crate::datadogV2::model::GpuBenchmarkCostGpus>> = None;
                let mut source: Option<crate::datadogV2::model::GpuBenchmarkCostSource> = None;
                let mut usd_per_hour: Option<f64> = None;
                let mut usd_per_million_output_tokens: Option<f64> = None;
                let mut usd_per_million_total_tokens: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "gpus" => {
                            gpus = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::GpuBenchmarkCostSource::UnparsedObject(_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "usd_per_hour" => {
                            usd_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "usd_per_million_output_tokens" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            usd_per_million_output_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "usd_per_million_total_tokens" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            usd_per_million_total_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let gpus = gpus.ok_or_else(|| M::Error::missing_field("gpus"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;
                let usd_per_hour =
                    usd_per_hour.ok_or_else(|| M::Error::missing_field("usd_per_hour"))?;

                let content = GpuBenchmarkCost {
                    gpus,
                    source,
                    usd_per_hour,
                    usd_per_million_output_tokens,
                    usd_per_million_total_tokens,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkCostVisitor)
    }
}
