// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The model deployment behind the endpoint, as GPU Monitoring identifies it. Runs record it, so runs of different benchmarks can be compared by deployment. Not part of the run definition.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDeployment {
    /// Datacenter of the deployment.
    #[serde(rename = "datacenter")]
    pub datacenter: Option<String>,
    /// Environment of the deployment.
    #[serde(rename = "env")]
    pub env: Option<String>,
    /// Value of the tag that names the deployment.
    #[serde(rename = "name")]
    pub name: String,
    /// Kubernetes namespace of the deployment.
    #[serde(rename = "namespace")]
    pub namespace: Option<String>,
    /// The metrics a model deployment is read from.
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::GpuBenchmarkDeploymentSource,
    /// The tag that names a model deployment.
    #[serde(rename = "tag_key")]
    pub tag_key: crate::datadogV2::model::GpuBenchmarkDeploymentTagKey,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkDeployment {
    pub fn new(
        name: String,
        source: crate::datadogV2::model::GpuBenchmarkDeploymentSource,
        tag_key: crate::datadogV2::model::GpuBenchmarkDeploymentTagKey,
    ) -> GpuBenchmarkDeployment {
        GpuBenchmarkDeployment {
            datacenter: None,
            env: None,
            name,
            namespace: None,
            source,
            tag_key,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn datacenter(mut self, value: String) -> Self {
        self.datacenter = Some(value);
        self
    }

    pub fn env(mut self, value: String) -> Self {
        self.env = Some(value);
        self
    }

    pub fn namespace(mut self, value: String) -> Self {
        self.namespace = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkDeployment {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDeploymentVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDeploymentVisitor {
            type Value = GpuBenchmarkDeployment;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut datacenter: Option<String> = None;
                let mut env: Option<String> = None;
                let mut name: Option<String> = None;
                let mut namespace: Option<String> = None;
                let mut source: Option<crate::datadogV2::model::GpuBenchmarkDeploymentSource> =
                    None;
                let mut tag_key: Option<crate::datadogV2::model::GpuBenchmarkDeploymentTagKey> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "datacenter" => {
                            if v.is_null() {
                                continue;
                            }
                            datacenter = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "env" => {
                            if v.is_null() {
                                continue;
                            }
                            env = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "namespace" => {
                            if v.is_null() {
                                continue;
                            }
                            namespace = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::GpuBenchmarkDeploymentSource::UnparsedObject(_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tag_key" => {
                            tag_key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _tag_key) = tag_key {
                                match _tag_key {
                                    crate::datadogV2::model::GpuBenchmarkDeploymentTagKey::UnparsedObject(_tag_key) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;
                let tag_key = tag_key.ok_or_else(|| M::Error::missing_field("tag_key"))?;

                let content = GpuBenchmarkDeployment {
                    datacenter,
                    env,
                    name,
                    namespace,
                    source,
                    tag_key,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkDeploymentVisitor)
    }
}
