// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Settings for creating the OpenAI Compliance integration account.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIComplianceIntegrationAccountSettingsRequest {
    /// ID of the ChatGPT workspace (a UUID), shown under **Workspace details** in the ChatGPT workspace settings. Use the workspace ID, not the organization ID. A value that is not a UUID is rejected with a `422` response.
    #[serde(rename = "openai_compliance_workspace_id")]
    pub openai_compliance_workspace_id: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIComplianceIntegrationAccountSettingsRequest {
    pub fn new(
        openai_compliance_workspace_id: String,
    ) -> OpenAIComplianceIntegrationAccountSettingsRequest {
        OpenAIComplianceIntegrationAccountSettingsRequest {
            openai_compliance_workspace_id,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for OpenAIComplianceIntegrationAccountSettingsRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIComplianceIntegrationAccountSettingsRequestVisitor;
        impl<'a> Visitor<'a> for OpenAIComplianceIntegrationAccountSettingsRequestVisitor {
            type Value = OpenAIComplianceIntegrationAccountSettingsRequest;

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
                let openai_compliance_workspace_id = openai_compliance_workspace_id
                    .ok_or_else(|| M::Error::missing_field("openai_compliance_workspace_id"))?;

                let content = OpenAIComplianceIntegrationAccountSettingsRequest {
                    openai_compliance_workspace_id,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OpenAIComplianceIntegrationAccountSettingsRequestVisitor)
    }
}
