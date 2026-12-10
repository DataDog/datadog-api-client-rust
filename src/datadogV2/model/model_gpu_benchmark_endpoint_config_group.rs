// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The endpoint's workers of one role, as declared: the fields of a captured group, with settings that take the configuration's source.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkEndpointConfigGroup {
    /// KV cache block size, in tokens.
    #[serde(rename = "block_size")]
    pub block_size: Option<i32>,
    /// Data parallel size.
    #[serde(rename = "data_parallel")]
    pub data_parallel: Option<i32>,
    /// Expert parallel size.
    #[serde(rename = "expert_parallel")]
    pub expert_parallel: Option<i32>,
    /// Share of GPU memory the engine may use, from 0 to 1.
    #[serde(rename = "gpu_memory_utilization")]
    pub gpu_memory_utilization: Option<f64>,
    /// GPU model.
    #[serde(rename = "gpu_model")]
    pub gpu_model: Option<String>,
    /// GPUs per replica.
    #[serde(rename = "gpus_per_replica")]
    pub gpus_per_replica: Option<i32>,
    /// Container image of the engine.
    #[serde(rename = "image")]
    pub image: Option<String>,
    /// Cloud instance type.
    #[serde(rename = "instance_type")]
    pub instance_type: Option<String>,
    /// Data type of the KV cache.
    #[serde(rename = "kv_cache_dtype")]
    pub kv_cache_dtype: Option<String>,
    /// KV cache capacity, in tokens.
    #[serde(rename = "kv_cache_size_tokens")]
    pub kv_cache_size_tokens: Option<i64>,
    /// KV cache offloading.
    #[serde(rename = "kv_offloading")]
    pub kv_offloading: Option<String>,
    /// Maximum number of tokens per batch.
    #[serde(rename = "max_batched_tokens")]
    pub max_batched_tokens: Option<i32>,
    /// Maximum model context length, in tokens.
    #[serde(rename = "max_model_len")]
    pub max_model_len: Option<i32>,
    /// Maximum number of sequences per batch.
    #[serde(rename = "max_num_seqs")]
    pub max_num_seqs: Option<i32>,
    /// Pipeline parallel size.
    #[serde(rename = "pipeline_parallel")]
    pub pipeline_parallel: Option<i32>,
    /// Whether prefix caching is on.
    #[serde(rename = "prefix_caching")]
    pub prefix_caching: Option<bool>,
    /// Quantization of the weights.
    #[serde(rename = "quantization")]
    pub quantization: Option<String>,
    /// Number of replicas.
    #[serde(rename = "replicas")]
    pub replicas: Option<i32>,
    /// Role of a group of workers of the deployment.
    #[serde(rename = "role")]
    pub role: crate::datadogV2::model::GpuBenchmarkConfigGroupRole,
    /// Other settings of the endpoint, at most 512 across groups.
    #[serde(rename = "settings")]
    pub settings: Vec<crate::datadogV2::model::GpuBenchmarkEndpointConfigSetting>,
    /// Speculative decoding method.
    #[serde(rename = "speculative_decoding")]
    pub speculative_decoding: Option<String>,
    /// Tensor parallel size.
    #[serde(rename = "tensor_parallel")]
    pub tensor_parallel: Option<i32>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkEndpointConfigGroup {
    pub fn new(
        role: crate::datadogV2::model::GpuBenchmarkConfigGroupRole,
        settings: Vec<crate::datadogV2::model::GpuBenchmarkEndpointConfigSetting>,
    ) -> GpuBenchmarkEndpointConfigGroup {
        GpuBenchmarkEndpointConfigGroup {
            block_size: None,
            data_parallel: None,
            expert_parallel: None,
            gpu_memory_utilization: None,
            gpu_model: None,
            gpus_per_replica: None,
            image: None,
            instance_type: None,
            kv_cache_dtype: None,
            kv_cache_size_tokens: None,
            kv_offloading: None,
            max_batched_tokens: None,
            max_model_len: None,
            max_num_seqs: None,
            pipeline_parallel: None,
            prefix_caching: None,
            quantization: None,
            replicas: None,
            role,
            settings,
            speculative_decoding: None,
            tensor_parallel: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn block_size(mut self, value: i32) -> Self {
        self.block_size = Some(value);
        self
    }

    pub fn data_parallel(mut self, value: i32) -> Self {
        self.data_parallel = Some(value);
        self
    }

    pub fn expert_parallel(mut self, value: i32) -> Self {
        self.expert_parallel = Some(value);
        self
    }

    pub fn gpu_memory_utilization(mut self, value: f64) -> Self {
        self.gpu_memory_utilization = Some(value);
        self
    }

    pub fn gpu_model(mut self, value: String) -> Self {
        self.gpu_model = Some(value);
        self
    }

    pub fn gpus_per_replica(mut self, value: i32) -> Self {
        self.gpus_per_replica = Some(value);
        self
    }

    pub fn image(mut self, value: String) -> Self {
        self.image = Some(value);
        self
    }

    pub fn instance_type(mut self, value: String) -> Self {
        self.instance_type = Some(value);
        self
    }

    pub fn kv_cache_dtype(mut self, value: String) -> Self {
        self.kv_cache_dtype = Some(value);
        self
    }

    pub fn kv_cache_size_tokens(mut self, value: i64) -> Self {
        self.kv_cache_size_tokens = Some(value);
        self
    }

    pub fn kv_offloading(mut self, value: String) -> Self {
        self.kv_offloading = Some(value);
        self
    }

    pub fn max_batched_tokens(mut self, value: i32) -> Self {
        self.max_batched_tokens = Some(value);
        self
    }

    pub fn max_model_len(mut self, value: i32) -> Self {
        self.max_model_len = Some(value);
        self
    }

    pub fn max_num_seqs(mut self, value: i32) -> Self {
        self.max_num_seqs = Some(value);
        self
    }

    pub fn pipeline_parallel(mut self, value: i32) -> Self {
        self.pipeline_parallel = Some(value);
        self
    }

    pub fn prefix_caching(mut self, value: bool) -> Self {
        self.prefix_caching = Some(value);
        self
    }

    pub fn quantization(mut self, value: String) -> Self {
        self.quantization = Some(value);
        self
    }

    pub fn replicas(mut self, value: i32) -> Self {
        self.replicas = Some(value);
        self
    }

    pub fn speculative_decoding(mut self, value: String) -> Self {
        self.speculative_decoding = Some(value);
        self
    }

    pub fn tensor_parallel(mut self, value: i32) -> Self {
        self.tensor_parallel = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkEndpointConfigGroup {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkEndpointConfigGroupVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkEndpointConfigGroupVisitor {
            type Value = GpuBenchmarkEndpointConfigGroup;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut block_size: Option<i32> = None;
                let mut data_parallel: Option<i32> = None;
                let mut expert_parallel: Option<i32> = None;
                let mut gpu_memory_utilization: Option<f64> = None;
                let mut gpu_model: Option<String> = None;
                let mut gpus_per_replica: Option<i32> = None;
                let mut image: Option<String> = None;
                let mut instance_type: Option<String> = None;
                let mut kv_cache_dtype: Option<String> = None;
                let mut kv_cache_size_tokens: Option<i64> = None;
                let mut kv_offloading: Option<String> = None;
                let mut max_batched_tokens: Option<i32> = None;
                let mut max_model_len: Option<i32> = None;
                let mut max_num_seqs: Option<i32> = None;
                let mut pipeline_parallel: Option<i32> = None;
                let mut prefix_caching: Option<bool> = None;
                let mut quantization: Option<String> = None;
                let mut replicas: Option<i32> = None;
                let mut role: Option<crate::datadogV2::model::GpuBenchmarkConfigGroupRole> = None;
                let mut settings: Option<
                    Vec<crate::datadogV2::model::GpuBenchmarkEndpointConfigSetting>,
                > = None;
                let mut speculative_decoding: Option<String> = None;
                let mut tensor_parallel: Option<i32> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "block_size" => {
                            if v.is_null() {
                                continue;
                            }
                            block_size = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_parallel" => {
                            if v.is_null() {
                                continue;
                            }
                            data_parallel =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expert_parallel" => {
                            if v.is_null() {
                                continue;
                            }
                            expert_parallel =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gpu_memory_utilization" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            gpu_memory_utilization =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gpu_model" => {
                            if v.is_null() {
                                continue;
                            }
                            gpu_model = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gpus_per_replica" => {
                            if v.is_null() {
                                continue;
                            }
                            gpus_per_replica =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "image" => {
                            if v.is_null() {
                                continue;
                            }
                            image = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "instance_type" => {
                            if v.is_null() {
                                continue;
                            }
                            instance_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kv_cache_dtype" => {
                            if v.is_null() {
                                continue;
                            }
                            kv_cache_dtype =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kv_cache_size_tokens" => {
                            if v.is_null() {
                                continue;
                            }
                            kv_cache_size_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kv_offloading" => {
                            if v.is_null() {
                                continue;
                            }
                            kv_offloading =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_batched_tokens" => {
                            if v.is_null() {
                                continue;
                            }
                            max_batched_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_model_len" => {
                            if v.is_null() {
                                continue;
                            }
                            max_model_len =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_num_seqs" => {
                            if v.is_null() {
                                continue;
                            }
                            max_num_seqs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pipeline_parallel" => {
                            if v.is_null() {
                                continue;
                            }
                            pipeline_parallel =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "prefix_caching" => {
                            if v.is_null() {
                                continue;
                            }
                            prefix_caching =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "quantization" => {
                            if v.is_null() {
                                continue;
                            }
                            quantization =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "replicas" => {
                            if v.is_null() {
                                continue;
                            }
                            replicas = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "role" => {
                            role = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _role) = role {
                                match _role {
                                    crate::datadogV2::model::GpuBenchmarkConfigGroupRole::UnparsedObject(_role) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "settings" => {
                            settings = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "speculative_decoding" => {
                            if v.is_null() {
                                continue;
                            }
                            speculative_decoding =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tensor_parallel" => {
                            if v.is_null() {
                                continue;
                            }
                            tensor_parallel =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let role = role.ok_or_else(|| M::Error::missing_field("role"))?;
                let settings = settings.ok_or_else(|| M::Error::missing_field("settings"))?;

                let content = GpuBenchmarkEndpointConfigGroup {
                    block_size,
                    data_parallel,
                    expert_parallel,
                    gpu_memory_utilization,
                    gpu_model,
                    gpus_per_replica,
                    image,
                    instance_type,
                    kv_cache_dtype,
                    kv_cache_size_tokens,
                    kv_offloading,
                    max_batched_tokens,
                    max_model_len,
                    max_num_seqs,
                    pipeline_parallel,
                    prefix_caching,
                    quantization,
                    replicas,
                    role,
                    settings,
                    speculative_decoding,
                    tensor_parallel,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkEndpointConfigGroupVisitor)
    }
}
