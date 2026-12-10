// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A setting of the deployment's start capture (`deployment_config.start`) that differs between the two runs.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDeploymentSettingDiff {
    /// `engine`, `engine_version`, `model`, a group field such as `tensor_parallel`, or `settings.<name>` for an engine setting.
    #[serde(rename = "field")]
    pub field: String,
    /// The value of the run compared with, empty when it was not reported.
    #[serde(rename = "from")]
    pub from: String,
    /// Where the engine setting of the run compared with was read: `manifest`, `metrics`, `endpoint`, `declared` or `baseten_api`.
    #[serde(rename = "from_source")]
    pub from_source: Option<String>,
    /// The group's role, matched between the runs. Omitted for the capture's own fields.
    #[serde(rename = "role")]
    pub role: Option<String>,
    /// The value of the run, empty when it was not reported.
    #[serde(rename = "to")]
    pub to: String,
    /// Where the engine setting of the run was read.
    #[serde(rename = "to_source")]
    pub to_source: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkDeploymentSettingDiff {
    pub fn new(field: String, from: String, to: String) -> GpuBenchmarkDeploymentSettingDiff {
        GpuBenchmarkDeploymentSettingDiff {
            field,
            from,
            from_source: None,
            role: None,
            to,
            to_source: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn from_source(mut self, value: String) -> Self {
        self.from_source = Some(value);
        self
    }

    pub fn role(mut self, value: String) -> Self {
        self.role = Some(value);
        self
    }

    pub fn to_source(mut self, value: String) -> Self {
        self.to_source = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkDeploymentSettingDiff {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDeploymentSettingDiffVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDeploymentSettingDiffVisitor {
            type Value = GpuBenchmarkDeploymentSettingDiff;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut field: Option<String> = None;
                let mut from: Option<String> = None;
                let mut from_source: Option<String> = None;
                let mut role: Option<String> = None;
                let mut to: Option<String> = None;
                let mut to_source: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "field" => {
                            field = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "from" => {
                            from = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "from_source" => {
                            if v.is_null() {
                                continue;
                            }
                            from_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "role" => {
                            if v.is_null() {
                                continue;
                            }
                            role = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "to" => {
                            to = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "to_source" => {
                            if v.is_null() {
                                continue;
                            }
                            to_source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let field = field.ok_or_else(|| M::Error::missing_field("field"))?;
                let from = from.ok_or_else(|| M::Error::missing_field("from"))?;
                let to = to.ok_or_else(|| M::Error::missing_field("to"))?;

                let content = GpuBenchmarkDeploymentSettingDiff {
                    field,
                    from,
                    from_source,
                    role,
                    to,
                    to_source,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkDeploymentSettingDiffVisitor)
    }
}
