// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Settings for updating the Azure OpenAI integration account. Only the provided fields are changed.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AzureOpenAIIntegrationAccountSettingsUpdate {
    /// Name of the Azure OpenAI model deployment that Datadog calls for evaluations, as set when you deployed the model. The deployed model must support structured output.
    #[serde(rename = "deployment_id")]
    pub deployment_id: Option<String>,
    /// Azure OpenAI API version to use, as in the `api-version` query parameter of the deployment's Target URI. LLM Observability evaluations require structured output, which Azure OpenAI supports from API version `2024-08-01-preview`.
    #[serde(rename = "model_version")]
    pub model_version: Option<String>,
    /// Name of the Azure OpenAI resource, as in `<https://<resource-name>.openai.azure.com`.> Only letters, digits, and hyphens are allowed. Any other value is rejected with a `422` response.
    #[serde(rename = "resource_id")]
    pub resource_id: Option<String>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AzureOpenAIIntegrationAccountSettingsUpdate {
    pub fn new() -> AzureOpenAIIntegrationAccountSettingsUpdate {
        AzureOpenAIIntegrationAccountSettingsUpdate {
            deployment_id: None,
            model_version: None,
            resource_id: None,
            _unparsed: false,
        }
    }

    pub fn deployment_id(mut self, value: String) -> Self {
        self.deployment_id = Some(value);
        self
    }

    pub fn model_version(mut self, value: String) -> Self {
        self.model_version = Some(value);
        self
    }

    pub fn resource_id(mut self, value: String) -> Self {
        self.resource_id = Some(value);
        self
    }
}

impl Default for AzureOpenAIIntegrationAccountSettingsUpdate {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for AzureOpenAIIntegrationAccountSettingsUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AzureOpenAIIntegrationAccountSettingsUpdateVisitor;
        impl<'a> Visitor<'a> for AzureOpenAIIntegrationAccountSettingsUpdateVisitor {
            type Value = AzureOpenAIIntegrationAccountSettingsUpdate;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut deployment_id: Option<String> = None;
                let mut model_version: Option<String> = None;
                let mut resource_id: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "deployment_id" => {
                            if v.is_null() {
                                continue;
                            }
                            deployment_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model_version" => {
                            if v.is_null() {
                                continue;
                            }
                            model_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_id" => {
                            if v.is_null() {
                                continue;
                            }
                            resource_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = AzureOpenAIIntegrationAccountSettingsUpdate {
                    deployment_id,
                    model_version,
                    resource_id,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AzureOpenAIIntegrationAccountSettingsUpdateVisitor)
    }
}
