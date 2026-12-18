// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data Datadog collects from OpenAI Compliance, keyed by dataflow ID. Each dataflow turns on a distinct type of collection. Set `enabled` to start or stop a dataflow. Every dataflow defaults to `false` when the account is created. On update, omitted fields keep their current values. Every dataflow requires a ChatGPT Enterprise or Edu workspace. If the workspace's Compliance API IP allowlist has entries, it must include the Datadog Webhooks IP ranges. If you enable a dataflow without these, Datadog stores the setting but collects no data. Logs older than 18 hours are not imported.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIComplianceIntegrationDataflowsRequest {
    /// ChatGPT conversation messages, shown in Agent Console. Requires the `chatgpt.enterprise.compliance_logs_platform.conversation_message.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-agent-console")]
    pub openai_compliance_agent_console:
        Option<crate::datadogV2::model::OpenAIComplianceAgentConsoleIntegrationDataflowRequest>,
    /// Connector linking and unlinking activity, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Logs appear only when the corresponding activity occurs in the workspace. Requires the `chatgpt.enterprise.compliance_logs_platform.app_auth_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-app-auth-logs")]
    pub openai_compliance_app_auth_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAppAuthLogsIntegrationDataflowRequest>,
    /// Requests and responses for apps used in ChatGPT, such as MCP connectors, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Logs appear only when the corresponding activity occurs in the workspace. Requires the `chatgpt.enterprise.compliance_logs_platform.app_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-app-logs")]
    pub openai_compliance_app_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAppLogsIntegrationDataflowRequest>,
    /// Workspace administration and configuration activity, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Requires the `chatgpt.enterprise.compliance_logs_platform.audit_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-audit-logs")]
    pub openai_compliance_audit_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAuditLogsIntegrationDataflowRequest>,
    /// User sign-in and authentication activity, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Requires the `chatgpt.enterprise.compliance_logs_platform.auth_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-auth-logs")]
    pub openai_compliance_auth_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAuthLogsIntegrationDataflowRequest>,
    /// Codex activity, including prompts, model responses, and tool and MCP calls, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Logs appear only when the corresponding activity occurs in the workspace. Requires the `chatgpt.enterprise.compliance_logs_platform.codex_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-codex-logs")]
    pub openai_compliance_codex_logs:
        Option<crate::datadogV2::model::OpenAIComplianceCodexLogsIntegrationDataflowRequest>,
    /// Findings from Codex code scanning, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Produces data only for workspaces that run Codex code scanning. Requires the `chatgpt.enterprise.compliance_logs_platform.codex_security_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-codex-security-logs")]
    pub openai_compliance_codex_security_logs: Option<
        crate::datadogV2::model::OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest,
    >,
    /// User and assistant messages in ChatGPT conversations, including message content, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Requires the `chatgpt.enterprise.compliance_logs_platform.conversation_message.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-conversation-messages")]
    pub openai_compliance_conversation_messages: Option<
        crate::datadogV2::model::OpenAIComplianceConversationMessagesIntegrationDataflowRequest,
    >,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIComplianceIntegrationDataflowsRequest {
    pub fn new() -> OpenAIComplianceIntegrationDataflowsRequest {
        OpenAIComplianceIntegrationDataflowsRequest {
            openai_compliance_agent_console: None,
            openai_compliance_app_auth_logs: None,
            openai_compliance_app_logs: None,
            openai_compliance_audit_logs: None,
            openai_compliance_auth_logs: None,
            openai_compliance_codex_logs: None,
            openai_compliance_codex_security_logs: None,
            openai_compliance_conversation_messages: None,
            _unparsed: false,
        }
    }

    pub fn openai_compliance_agent_console(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAgentConsoleIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_agent_console = Some(value);
        self
    }

    pub fn openai_compliance_app_auth_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAppAuthLogsIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_app_auth_logs = Some(value);
        self
    }

    pub fn openai_compliance_app_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAppLogsIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_app_logs = Some(value);
        self
    }

    pub fn openai_compliance_audit_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAuditLogsIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_audit_logs = Some(value);
        self
    }

    pub fn openai_compliance_auth_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAuthLogsIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_auth_logs = Some(value);
        self
    }

    pub fn openai_compliance_codex_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceCodexLogsIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_codex_logs = Some(value);
        self
    }

    pub fn openai_compliance_codex_security_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_codex_security_logs = Some(value);
        self
    }

    pub fn openai_compliance_conversation_messages(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceConversationMessagesIntegrationDataflowRequest,
    ) -> Self {
        self.openai_compliance_conversation_messages = Some(value);
        self
    }
}

impl Default for OpenAIComplianceIntegrationDataflowsRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OpenAIComplianceIntegrationDataflowsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIComplianceIntegrationDataflowsRequestVisitor;
        impl<'a> Visitor<'a> for OpenAIComplianceIntegrationDataflowsRequestVisitor {
            type Value = OpenAIComplianceIntegrationDataflowsRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut openai_compliance_agent_console: Option<
                    crate::datadogV2::model::OpenAIComplianceAgentConsoleIntegrationDataflowRequest,
                > = None;
                let mut openai_compliance_app_auth_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAppAuthLogsIntegrationDataflowRequest,
                > = None;
                let mut openai_compliance_app_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAppLogsIntegrationDataflowRequest,
                > = None;
                let mut openai_compliance_audit_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAuditLogsIntegrationDataflowRequest,
                > = None;
                let mut openai_compliance_auth_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAuthLogsIntegrationDataflowRequest,
                > = None;
                let mut openai_compliance_codex_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceCodexLogsIntegrationDataflowRequest,
                > = None;
                let mut openai_compliance_codex_security_logs: Option<crate::datadogV2::model::OpenAIComplianceCodexSecurityLogsIntegrationDataflowRequest> = None;
                let mut openai_compliance_conversation_messages: Option<crate::datadogV2::model::OpenAIComplianceConversationMessagesIntegrationDataflowRequest> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "openai-compliance-agent-console" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_agent_console =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "openai-compliance-app-auth-logs" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_app_auth_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "openai-compliance-app-logs" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_app_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "openai-compliance-audit-logs" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_audit_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "openai-compliance-auth-logs" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_auth_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "openai-compliance-codex-logs" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_codex_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "openai-compliance-codex-security-logs" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_codex_security_logs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "openai-compliance-conversation-messages" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_conversation_messages =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = OpenAIComplianceIntegrationDataflowsRequest {
                    openai_compliance_agent_console,
                    openai_compliance_app_auth_logs,
                    openai_compliance_app_logs,
                    openai_compliance_audit_logs,
                    openai_compliance_auth_logs,
                    openai_compliance_codex_logs,
                    openai_compliance_codex_security_logs,
                    openai_compliance_conversation_messages,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OpenAIComplianceIntegrationDataflowsRequestVisitor)
    }
}
