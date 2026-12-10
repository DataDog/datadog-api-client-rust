// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The traffic of a run: synthetic prompts, a scenario, or the organization's own dataset. Part of the run definition. On update, it replaces the stored workload as a whole.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkWorkload {
    /// Number of requests in flight at once: 1 to 1024, or with a scenario, the number of sessions replayed at once, 1 to 128.
    #[serde(rename = "concurrency")]
    pub concurrency: i64,
    /// A dataset of the organization, replayed instead of synthetic prompts: `input_tokens`,
    /// `output_tokens`, `turns` and `dataset_entries` keep their values but are ignored. Not
    /// allowed with a scenario. The dataset must be ready, and where the benchmark runs: an
    /// uploaded dataset for runs from Datadog, a dataset in the same cluster for runs in a
    /// cluster.
    #[serde(rename = "dataset")]
    pub dataset: Option<crate::datadogV2::model::GpuBenchmarkWorkloadDataset>,
    /// Number of synthetic conversations generated and cycled through.
    #[serde(rename = "dataset_entries")]
    pub dataset_entries: Option<i64>,
    /// Pins each replayed request's `min_tokens` to its recorded output length, so that a server that ends responses early, for example after a tool call despite `ignore_eos`, still generates the recorded tokens. Only with `scenario` or `dataset`.
    #[serde(rename = "force_min_tokens")]
    pub force_min_tokens: Option<bool>,
    /// A normal distribution of a count, such as tokens or turns.
    #[serde(rename = "input_tokens")]
    pub input_tokens: crate::datadogV2::model::GpuBenchmarkDistribution,
    /// A normal distribution of a count, such as tokens or turns.
    #[serde(rename = "output_tokens")]
    pub output_tokens: crate::datadogV2::model::GpuBenchmarkDistribution,
    /// Seed of prompt generation, so that runs send the same prompts. Unset leaves runs unseeded, except a scenario's, which default to 42.
    #[serde(rename = "random_seed")]
    pub random_seed: Option<i64>,
    /// Number of requests measured. Every turn of a conversation counts.
    #[serde(rename = "request_count")]
    pub request_count: i64,
    /// A named AIPerf scenario, which fixes everything but the load.
    #[serde(rename = "scenario")]
    pub scenario: Option<crate::datadogV2::model::GpuBenchmarkScenario>,
    /// A normal distribution of a count, such as tokens or turns.
    #[serde(rename = "turns")]
    pub turns: Option<crate::datadogV2::model::GpuBenchmarkDistribution>,
    /// Concurrency of the warm-up phase. Defaults to `concurrency`.
    #[serde(rename = "warmup_concurrency")]
    pub warmup_concurrency: Option<i64>,
    /// Number of requests sent before measuring.
    #[serde(rename = "warmup_request_count")]
    pub warmup_request_count: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkWorkload {
    pub fn new(
        concurrency: i64,
        input_tokens: crate::datadogV2::model::GpuBenchmarkDistribution,
        output_tokens: crate::datadogV2::model::GpuBenchmarkDistribution,
        request_count: i64,
        warmup_request_count: i64,
    ) -> GpuBenchmarkWorkload {
        GpuBenchmarkWorkload {
            concurrency,
            dataset: None,
            dataset_entries: None,
            force_min_tokens: None,
            input_tokens,
            output_tokens,
            random_seed: None,
            request_count,
            scenario: None,
            turns: None,
            warmup_concurrency: None,
            warmup_request_count,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn dataset(mut self, value: crate::datadogV2::model::GpuBenchmarkWorkloadDataset) -> Self {
        self.dataset = Some(value);
        self
    }

    pub fn dataset_entries(mut self, value: i64) -> Self {
        self.dataset_entries = Some(value);
        self
    }

    pub fn force_min_tokens(mut self, value: bool) -> Self {
        self.force_min_tokens = Some(value);
        self
    }

    pub fn random_seed(mut self, value: i64) -> Self {
        self.random_seed = Some(value);
        self
    }

    pub fn scenario(mut self, value: crate::datadogV2::model::GpuBenchmarkScenario) -> Self {
        self.scenario = Some(value);
        self
    }

    pub fn turns(mut self, value: crate::datadogV2::model::GpuBenchmarkDistribution) -> Self {
        self.turns = Some(value);
        self
    }

    pub fn warmup_concurrency(mut self, value: i64) -> Self {
        self.warmup_concurrency = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkWorkload {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkWorkloadVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkWorkloadVisitor {
            type Value = GpuBenchmarkWorkload;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut concurrency: Option<i64> = None;
                let mut dataset: Option<crate::datadogV2::model::GpuBenchmarkWorkloadDataset> =
                    None;
                let mut dataset_entries: Option<i64> = None;
                let mut force_min_tokens: Option<bool> = None;
                let mut input_tokens: Option<crate::datadogV2::model::GpuBenchmarkDistribution> =
                    None;
                let mut output_tokens: Option<crate::datadogV2::model::GpuBenchmarkDistribution> =
                    None;
                let mut random_seed: Option<i64> = None;
                let mut request_count: Option<i64> = None;
                let mut scenario: Option<crate::datadogV2::model::GpuBenchmarkScenario> = None;
                let mut turns: Option<crate::datadogV2::model::GpuBenchmarkDistribution> = None;
                let mut warmup_concurrency: Option<i64> = None;
                let mut warmup_request_count: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "concurrency" => {
                            concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dataset" => {
                            if v.is_null() {
                                continue;
                            }
                            dataset = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dataset_entries" => {
                            if v.is_null() {
                                continue;
                            }
                            dataset_entries =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "force_min_tokens" => {
                            if v.is_null() {
                                continue;
                            }
                            force_min_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "input_tokens" => {
                            input_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "output_tokens" => {
                            output_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "random_seed" => {
                            if v.is_null() {
                                continue;
                            }
                            random_seed =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "request_count" => {
                            request_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scenario" => {
                            if v.is_null() {
                                continue;
                            }
                            scenario = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "turns" => {
                            if v.is_null() {
                                continue;
                            }
                            turns = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "warmup_concurrency" => {
                            if v.is_null() {
                                continue;
                            }
                            warmup_concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "warmup_request_count" => {
                            warmup_request_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let concurrency =
                    concurrency.ok_or_else(|| M::Error::missing_field("concurrency"))?;
                let input_tokens =
                    input_tokens.ok_or_else(|| M::Error::missing_field("input_tokens"))?;
                let output_tokens =
                    output_tokens.ok_or_else(|| M::Error::missing_field("output_tokens"))?;
                let request_count =
                    request_count.ok_or_else(|| M::Error::missing_field("request_count"))?;
                let warmup_request_count = warmup_request_count
                    .ok_or_else(|| M::Error::missing_field("warmup_request_count"))?;

                let content = GpuBenchmarkWorkload {
                    concurrency,
                    dataset,
                    dataset_entries,
                    force_min_tokens,
                    input_tokens,
                    output_tokens,
                    random_seed,
                    request_count,
                    scenario,
                    turns,
                    warmup_concurrency,
                    warmup_request_count,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkWorkloadVisitor)
    }
}
