// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Settings for updating the OpenAI Compliance integration account. Only the provided fields are changed.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIComplianceIntegrationAccountSettingsUpdate {
    /// ID of the ChatGPT workspace (a UUID), shown under **Workspace details** in the ChatGPT workspace settings. Use the workspace ID, not the organization ID. A value that is not a UUID is rejected with a `422` response.
    #[serde(rename = "openai_compliance_workspace_id")]
    pub openai_compliance_workspace_id: Option<String>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIComplianceIntegrationAccountSettingsUpdate {
    pub fn new() -> OpenAIComplianceIntegrationAccountSettingsUpdate {
        OpenAIComplianceIntegrationAccountSettingsUpdate {
            openai_compliance_workspace_id: None,
            _unparsed: false,
        }
    }

    pub fn openai_compliance_workspace_id(mut self, value: String) -> Self {
        self.openai_compliance_workspace_id = Some(value);
        self
    }
}

impl Default for OpenAIComplianceIntegrationAccountSettingsUpdate {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OpenAIComplianceIntegrationAccountSettingsUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIComplianceIntegrationAccountSettingsUpdateVisitor;
        impl<'a> Visitor<'a> for OpenAIComplianceIntegrationAccountSettingsUpdateVisitor {
            type Value = OpenAIComplianceIntegrationAccountSettingsUpdate;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut openai_compliance_workspace_id: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "openai_compliance_workspace_id" => {
                            if v.is_null() {
                                continue;
                            }
                            openai_compliance_workspace_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = OpenAIComplianceIntegrationAccountSettingsUpdate {
                    openai_compliance_workspace_id,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OpenAIComplianceIntegrationAccountSettingsUpdateVisitor)
    }
}
