// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data Datadog collects from OpenAI Audit Logs, keyed by dataflow ID.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIAuditLogsIntegrationDataflowsResponse {
    /// Audit logs from the OpenAI API Platform, covering API key, project, service account, user, invite, and login activity, along with role assignments, groups, SSO and SCIM, IP allowlist, certificate, and rate limit changes. Use them to investigate administrative activity in [Log Management](<https://docs.datadoghq.com/logs/>) and build detections in [Cloud SIEM](<https://docs.datadoghq.com/security/cloud_siem/>). Requires audit logging to be enabled in the OpenAI organization. Without it, this dataflow collects no data.
    #[serde(rename = "openai-audit-logs")]
    pub openai_audit_logs:
        Option<crate::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowResponse>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIAuditLogsIntegrationDataflowsResponse {
    pub fn new() -> OpenAIAuditLogsIntegrationDataflowsResponse {
        OpenAIAuditLogsIntegrationDataflowsResponse {
            openai_audit_logs: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn openai_audit_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowResponse,
    ) -> Self {
        self.openai_audit_logs = Some(value);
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

impl Default for OpenAIAuditLogsIntegrationDataflowsResponse {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OpenAIAuditLogsIntegrationDataflowsResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIAuditLogsIntegrationDataflowsResponseVisitor;
        impl<'a> Visitor<'a> for OpenAIAuditLogsIntegrationDataflowsResponseVisitor {
            type Value = OpenAIAuditLogsIntegrationDataflowsResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut openai_audit_logs: Option<
                    crate::datadogV2::model::OpenAIAuditLogsAuditLogsIntegrationDataflowResponse,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "openai-audit-logs" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_audit_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = OpenAIAuditLogsIntegrationDataflowsResponse {
                    openai_audit_logs,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OpenAIAuditLogsIntegrationDataflowsResponseVisitor)
    }
}
