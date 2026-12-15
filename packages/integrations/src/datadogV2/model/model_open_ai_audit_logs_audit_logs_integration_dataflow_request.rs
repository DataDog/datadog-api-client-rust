// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Audit logs from the OpenAI API Platform, covering API key, project, service account, user, invite, and login activity, along with role assignments, groups, SSO and SCIM, IP allowlist, certificate, and rate limit changes. Use them to investigate administrative activity in [Log Management](<https://docs.datadoghq.com/logs/>) and build detections in [Cloud SIEM](<https://docs.datadoghq.com/security/cloud_siem/>). Requires audit logging to be enabled in the OpenAI organization. Without it, this dataflow collects no data. Events older than 18 hours are not imported.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIAuditLogsAuditLogsIntegrationDataflowRequest {
    /// Whether Datadog collects this data. Required on create. Set to `true` to collect audit logs or `false` to stop collection.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIAuditLogsAuditLogsIntegrationDataflowRequest {
    pub fn new(enabled: bool) -> OpenAIAuditLogsAuditLogsIntegrationDataflowRequest {
        OpenAIAuditLogsAuditLogsIntegrationDataflowRequest {
            enabled,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for OpenAIAuditLogsAuditLogsIntegrationDataflowRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIAuditLogsAuditLogsIntegrationDataflowRequestVisitor;
        impl<'a> Visitor<'a> for OpenAIAuditLogsAuditLogsIntegrationDataflowRequestVisitor {
            type Value = OpenAIAuditLogsAuditLogsIntegrationDataflowRequest;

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

                let content =
                    OpenAIAuditLogsAuditLogsIntegrationDataflowRequest { enabled, _unparsed };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OpenAIAuditLogsAuditLogsIntegrationDataflowRequestVisitor)
    }
}
