// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data Datadog collects from OpenAI Compliance, keyed by dataflow ID.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIComplianceIntegrationDataflowsResponse {
    /// ChatGPT conversation messages, shown in Agent Console. Requires the `chatgpt.enterprise.compliance_logs_platform.conversation_message.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-agent-console")]
    pub openai_compliance_agent_console:
        Option<crate::datadogV2::model::OpenAIComplianceAgentConsoleIntegrationDataflowResponse>,
    /// Connector linking and unlinking activity, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Logs appear only when the corresponding activity occurs in the workspace. Requires the `chatgpt.enterprise.compliance_logs_platform.app_auth_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-app-auth-logs")]
    pub openai_compliance_app_auth_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAppAuthLogsIntegrationDataflowResponse>,
    /// Requests and responses for apps used in ChatGPT, such as MCP connectors, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Logs appear only when the corresponding activity occurs in the workspace. Requires the `chatgpt.enterprise.compliance_logs_platform.app_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-app-logs")]
    pub openai_compliance_app_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAppLogsIntegrationDataflowResponse>,
    /// Workspace administration and configuration activity, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Requires the `chatgpt.enterprise.compliance_logs_platform.audit_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-audit-logs")]
    pub openai_compliance_audit_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAuditLogsIntegrationDataflowResponse>,
    /// User sign-in and authentication activity, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Requires the `chatgpt.enterprise.compliance_logs_platform.auth_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-auth-logs")]
    pub openai_compliance_auth_logs:
        Option<crate::datadogV2::model::OpenAIComplianceAuthLogsIntegrationDataflowResponse>,
    /// Codex activity, including prompts, model responses, and tool and MCP calls, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Logs appear only when the corresponding activity occurs in the workspace. Requires the `chatgpt.enterprise.compliance_logs_platform.codex_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-codex-logs")]
    pub openai_compliance_codex_logs:
        Option<crate::datadogV2::model::OpenAIComplianceCodexLogsIntegrationDataflowResponse>,
    /// Findings from Codex code scanning, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Produces data only for workspaces that run Codex code scanning. Requires the `chatgpt.enterprise.compliance_logs_platform.codex_security_log.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-codex-security-logs")]
    pub openai_compliance_codex_security_logs: Option<
        crate::datadogV2::model::OpenAIComplianceCodexSecurityLogsIntegrationDataflowResponse,
    >,
    /// User and assistant messages in ChatGPT conversations, including message content, collected into [Log Management](<https://docs.datadoghq.com/logs/>) with the source `openai-compliance`. Requires the `chatgpt.enterprise.compliance_logs_platform.conversation_message.read` scope on the API key. Without it, this dataflow collects no data.
    #[serde(rename = "openai-compliance-conversation-messages")]
    pub openai_compliance_conversation_messages: Option<
        crate::datadogV2::model::OpenAIComplianceConversationMessagesIntegrationDataflowResponse,
    >,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIComplianceIntegrationDataflowsResponse {
    pub fn new() -> OpenAIComplianceIntegrationDataflowsResponse {
        OpenAIComplianceIntegrationDataflowsResponse {
            openai_compliance_agent_console: None,
            openai_compliance_app_auth_logs: None,
            openai_compliance_app_logs: None,
            openai_compliance_audit_logs: None,
            openai_compliance_auth_logs: None,
            openai_compliance_codex_logs: None,
            openai_compliance_codex_security_logs: None,
            openai_compliance_conversation_messages: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn openai_compliance_agent_console(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAgentConsoleIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_agent_console = Some(value);
        self
    }

    pub fn openai_compliance_app_auth_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAppAuthLogsIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_app_auth_logs = Some(value);
        self
    }

    pub fn openai_compliance_app_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAppLogsIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_app_logs = Some(value);
        self
    }

    pub fn openai_compliance_audit_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAuditLogsIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_audit_logs = Some(value);
        self
    }

    pub fn openai_compliance_auth_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceAuthLogsIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_auth_logs = Some(value);
        self
    }

    pub fn openai_compliance_codex_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceCodexLogsIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_codex_logs = Some(value);
        self
    }

    pub fn openai_compliance_codex_security_logs(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceCodexSecurityLogsIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_codex_security_logs = Some(value);
        self
    }

    pub fn openai_compliance_conversation_messages(
        mut self,
        value: crate::datadogV2::model::OpenAIComplianceConversationMessagesIntegrationDataflowResponse,
    ) -> Self {
        self.openai_compliance_conversation_messages = Some(value);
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

impl Default for OpenAIComplianceIntegrationDataflowsResponse {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OpenAIComplianceIntegrationDataflowsResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIComplianceIntegrationDataflowsResponseVisitor;
        impl<'a> Visitor<'a> for OpenAIComplianceIntegrationDataflowsResponseVisitor {
            type Value = OpenAIComplianceIntegrationDataflowsResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut openai_compliance_agent_console: Option<crate::datadogV2::model::OpenAIComplianceAgentConsoleIntegrationDataflowResponse> = None;
                let mut openai_compliance_app_auth_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAppAuthLogsIntegrationDataflowResponse,
                > = None;
                let mut openai_compliance_app_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAppLogsIntegrationDataflowResponse,
                > = None;
                let mut openai_compliance_audit_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAuditLogsIntegrationDataflowResponse,
                > = None;
                let mut openai_compliance_auth_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceAuthLogsIntegrationDataflowResponse,
                > = None;
                let mut openai_compliance_codex_logs: Option<
                    crate::datadogV2::model::OpenAIComplianceCodexLogsIntegrationDataflowResponse,
                > = None;
                let mut openai_compliance_codex_security_logs: Option<crate::datadogV2::model::OpenAIComplianceCodexSecurityLogsIntegrationDataflowResponse> = None;
                let mut openai_compliance_conversation_messages: Option<crate::datadogV2::model::OpenAIComplianceConversationMessagesIntegrationDataflowResponse> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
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
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = OpenAIComplianceIntegrationDataflowsResponse {
                    openai_compliance_agent_console,
                    openai_compliance_app_auth_logs,
                    openai_compliance_app_logs,
                    openai_compliance_audit_logs,
                    openai_compliance_auth_logs,
                    openai_compliance_codex_logs,
                    openai_compliance_codex_security_logs,
                    openai_compliance_conversation_messages,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OpenAIComplianceIntegrationDataflowsResponseVisitor)
    }
}
