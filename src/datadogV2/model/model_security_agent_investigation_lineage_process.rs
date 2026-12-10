// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A process in a process tree.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentInvestigationLineageProcess {
    /// Command line of the process. URLs and email addresses in it are rewritten so they can't be clicked,
    /// such as `<hxxps://example[.]com`.>
    #[serde(rename = "command_line")]
    pub command_line: Option<String>,
    /// Path of the process's executable.
    #[serde(rename = "image_path")]
    pub image_path: Option<String>,
    /// Whether the alert was raised on this process.
    #[serde(rename = "is_alert_process")]
    pub is_alert_process: bool,
    /// ID of the parent process.
    #[serde(rename = "parent_process_id")]
    pub parent_process_id: Option<String>,
    /// When the parent process started.
    #[serde(rename = "parent_start_time")]
    pub parent_start_time: Option<String>,
    /// Operating system ID of the process.
    #[serde(rename = "pid")]
    pub pid: Option<i64>,
    /// ID of the process, as the endpoint security product reports it.
    #[serde(rename = "process_id")]
    pub process_id: String,
    /// When the process started.
    #[serde(rename = "start_time")]
    pub start_time: Option<String>,
    /// The step that investigated this process, as named in `steps`.
    #[serde(rename = "step")]
    pub step: Option<String>,
    /// Verdict on the process. Absent when the process has none.
    #[serde(rename = "verdict")]
    pub verdict: Option<crate::datadogV2::model::SecurityAgentInvestigationLineageProcessVerdict>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentInvestigationLineageProcess {
    pub fn new(
        is_alert_process: bool,
        process_id: String,
    ) -> SecurityAgentInvestigationLineageProcess {
        SecurityAgentInvestigationLineageProcess {
            command_line: None,
            image_path: None,
            is_alert_process,
            parent_process_id: None,
            parent_start_time: None,
            pid: None,
            process_id,
            start_time: None,
            step: None,
            verdict: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn command_line(mut self, value: String) -> Self {
        self.command_line = Some(value);
        self
    }

    pub fn image_path(mut self, value: String) -> Self {
        self.image_path = Some(value);
        self
    }

    pub fn parent_process_id(mut self, value: String) -> Self {
        self.parent_process_id = Some(value);
        self
    }

    pub fn parent_start_time(mut self, value: String) -> Self {
        self.parent_start_time = Some(value);
        self
    }

    pub fn pid(mut self, value: i64) -> Self {
        self.pid = Some(value);
        self
    }

    pub fn start_time(mut self, value: String) -> Self {
        self.start_time = Some(value);
        self
    }

    pub fn step(mut self, value: String) -> Self {
        self.step = Some(value);
        self
    }

    pub fn verdict(
        mut self,
        value: crate::datadogV2::model::SecurityAgentInvestigationLineageProcessVerdict,
    ) -> Self {
        self.verdict = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentInvestigationLineageProcess {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentInvestigationLineageProcessVisitor;
        impl<'a> Visitor<'a> for SecurityAgentInvestigationLineageProcessVisitor {
            type Value = SecurityAgentInvestigationLineageProcess;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut command_line: Option<String> = None;
                let mut image_path: Option<String> = None;
                let mut is_alert_process: Option<bool> = None;
                let mut parent_process_id: Option<String> = None;
                let mut parent_start_time: Option<String> = None;
                let mut pid: Option<i64> = None;
                let mut process_id: Option<String> = None;
                let mut start_time: Option<String> = None;
                let mut step: Option<String> = None;
                let mut verdict: Option<
                    crate::datadogV2::model::SecurityAgentInvestigationLineageProcessVerdict,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "command_line" => {
                            if v.is_null() {
                                continue;
                            }
                            command_line =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "image_path" => {
                            if v.is_null() {
                                continue;
                            }
                            image_path = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_alert_process" => {
                            is_alert_process =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "parent_process_id" => {
                            if v.is_null() {
                                continue;
                            }
                            parent_process_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "parent_start_time" => {
                            if v.is_null() {
                                continue;
                            }
                            parent_start_time =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pid" => {
                            if v.is_null() {
                                continue;
                            }
                            pid = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "process_id" => {
                            process_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "start_time" => {
                            if v.is_null() {
                                continue;
                            }
                            start_time = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "step" => {
                            if v.is_null() {
                                continue;
                            }
                            step = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "verdict" => {
                            if v.is_null() {
                                continue;
                            }
                            verdict = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _verdict) = verdict {
                                match _verdict {
                                    crate::datadogV2::model::SecurityAgentInvestigationLineageProcessVerdict::UnparsedObject(_verdict) => {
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
                let is_alert_process =
                    is_alert_process.ok_or_else(|| M::Error::missing_field("is_alert_process"))?;
                let process_id = process_id.ok_or_else(|| M::Error::missing_field("process_id"))?;

                let content = SecurityAgentInvestigationLineageProcess {
                    command_line,
                    image_path,
                    is_alert_process,
                    parent_process_id,
                    parent_start_time,
                    pid,
                    process_id,
                    start_time,
                    step,
                    verdict,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentInvestigationLineageProcessVisitor)
    }
}
