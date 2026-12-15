// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Settings configured on the Azure OpenAI integration account.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AzureOpenAIIntegrationAccountSettingsResponse {
    /// Name of the Azure OpenAI model deployment that Datadog calls for evaluations. The deployed model must support structured output.
    #[serde(rename = "deployment_id")]
    pub deployment_id: String,
    /// Azure OpenAI API version used, as in the `api-version` query parameter of the deployment's Target URI.
    #[serde(rename = "model_version")]
    pub model_version: String,
    /// Name of the Azure OpenAI resource, as in `<https://<resource-name>.openai.azure.com`.>
    #[serde(rename = "resource_id")]
    pub resource_id: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AzureOpenAIIntegrationAccountSettingsResponse {
    pub fn new(
        deployment_id: String,
        model_version: String,
        resource_id: String,
    ) -> AzureOpenAIIntegrationAccountSettingsResponse {
        AzureOpenAIIntegrationAccountSettingsResponse {
            deployment_id,
            model_version,
            resource_id,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for AzureOpenAIIntegrationAccountSettingsResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AzureOpenAIIntegrationAccountSettingsResponseVisitor;
        impl<'a> Visitor<'a> for AzureOpenAIIntegrationAccountSettingsResponseVisitor {
            type Value = AzureOpenAIIntegrationAccountSettingsResponse;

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
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "deployment_id" => {
                            deployment_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model_version" => {
                            model_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_id" => {
                            resource_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let deployment_id =
                    deployment_id.ok_or_else(|| M::Error::missing_field("deployment_id"))?;
                let model_version =
                    model_version.ok_or_else(|| M::Error::missing_field("model_version"))?;
                let resource_id =
                    resource_id.ok_or_else(|| M::Error::missing_field("resource_id"))?;

                let content = AzureOpenAIIntegrationAccountSettingsResponse {
                    deployment_id,
                    model_version,
                    resource_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AzureOpenAIIntegrationAccountSettingsResponseVisitor)
    }
}
