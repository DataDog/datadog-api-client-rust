// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data Datadog collects from OpenAI Audit Logs, keyed by dataflow ID. Set `enabled` to start or stop a dataflow. Creating an account requires `openai-audit-logs` with `enabled` set explicitly. On update, omitted fields keep their current values. Every dataflow requires audit logging to be enabled in your OpenAI organization. If you enable a dataflow without it, Datadog stores the setting but collects no data.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIAuditLogsIntegrationDataflowsRequest {
    /// Audit logs from the OpenAI API Platform, covering API key, project, service account, user, invite, and login activity, along with role assignments, groups, SSO and SCIM, IP allowlist, certificate, and rate limit changes. Use them to investigate administrative activity in [Log Management](<https://docs.datadoghq.com/logs/>) and build detections in [Cloud SIEM](<https://docs.datadoghq.com/security/cloud_siem/>). Requires audit logging to be enabled in the OpenAI organization. Without it, this dataflow collects no data. Events older than 18 hours are not imported.
    #[serde(rename = "openai-audit-logs")]
    pub openai_audit_logs:
        crate::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowRequest,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIAuditLogsIntegrationDataflowsRequest {
    pub fn new(
        openai_audit_logs: crate::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowRequest,
    ) -> OpenAIAuditLogsIntegrationDataflowsRequest {
        OpenAIAuditLogsIntegrationDataflowsRequest {
            openai_audit_logs,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for OpenAIAuditLogsIntegrationDataflowsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIAuditLogsIntegrationDataflowsRequestVisitor;
        impl<'a> Visitor<'a> for OpenAIAuditLogsIntegrationDataflowsRequestVisitor {
            type Value = OpenAIAuditLogsIntegrationDataflowsRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut openai_audit_logs: Option<
                    crate::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowRequest,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "openai-audit-logs" => {
                            openai_audit_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let openai_audit_logs = openai_audit_logs
                    .ok_or_else(|| M::Error::missing_field("openai_audit_logs"))?;

                let content = OpenAIAuditLogsIntegrationDataflowsRequest {
                    openai_audit_logs,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OpenAIAuditLogsIntegrationDataflowsRequestVisitor)
    }
}
