// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Findings from Codex code scanning, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Produces data only for workspaces that run Codex code scanning. Requires the `chatgpt.enterprise.compliance_logs_platform.codex_security_log.read` scope on the API key. Without it, this dataflow collects no data.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest {
    /// Whether Datadog collects this data. Defaults to `false`. Set to `true` to start collection.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest {
    pub fn new(enabled: bool) -> OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest {
        OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest {
            enabled,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequestVisitor;
        impl<'a> Visitor<'a> for OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequestVisitor {
            type Value = OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut enabled: Option<bool> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;

                let content = OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest {
                    enabled,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequestVisitor)
    }
}
