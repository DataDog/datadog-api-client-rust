// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The model deployment to link the benchmark to, replaced whole. `{}` removes the link. Otherwise `source`, `tag_key` and `name` are required, as on creation.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDeploymentUpdate {
    /// Datacenter of the deployment.
    #[serde(rename = "datacenter")]
    pub datacenter: Option<String>,
    /// Environment of the deployment.
    #[serde(rename = "env")]
    pub env: Option<String>,
    /// Value of the tag that names the deployment.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Kubernetes namespace of the deployment.
    #[serde(rename = "namespace")]
    pub namespace: Option<String>,
    /// The metrics a model deployment is read from.
    #[serde(rename = "source")]
    pub source: Option<crate::datadogV2::model::GpuBenchmarkDeploymentSource>,
    /// The tag that names a model deployment.
    #[serde(rename = "tag_key")]
    pub tag_key: Option<crate::datadogV2::model::GpuBenchmarkDeploymentTagKey>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkDeploymentUpdate {
    pub fn new() -> GpuBenchmarkDeploymentUpdate {
        GpuBenchmarkDeploymentUpdate {
            datacenter: None,
            env: None,
            name: None,
            namespace: None,
            source: None,
            tag_key: None,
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

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn namespace(mut self, value: String) -> Self {
        self.namespace = Some(value);
        self
    }

    pub fn source(mut self, value: crate::datadogV2::model::GpuBenchmarkDeploymentSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn tag_key(mut self, value: crate::datadogV2::model::GpuBenchmarkDeploymentTagKey) -> Self {
        self.tag_key = Some(value);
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

impl Default for GpuBenchmarkDeploymentUpdate {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkDeploymentUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDeploymentUpdateVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDeploymentUpdateVisitor {
            type Value = GpuBenchmarkDeploymentUpdate;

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
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "namespace" => {
                            if v.is_null() {
                                continue;
                            }
                            namespace = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            if v.is_null() {
                                continue;
                            }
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
                            if v.is_null() {
                                continue;
                            }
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

                let content = GpuBenchmarkDeploymentUpdate {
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

        deserializer.deserialize_any(GpuBenchmarkDeploymentUpdateVisitor)
    }
}
