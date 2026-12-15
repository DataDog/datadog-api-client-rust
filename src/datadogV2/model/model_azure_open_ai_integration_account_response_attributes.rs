// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an Azure OpenAI integration account returned in responses.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AzureOpenAIIntegrationAccountResponseAttributes {
    /// Authentication configured on the Azure OpenAI integration account.
    #[serde(rename = "authentication")]
    pub authentication:
        Option<crate::datadogV2::model::AzureOpenAIIntegrationAccountAuthenticationResponse>,
    /// Human-readable name of the Azure OpenAI integration account.
    #[serde(rename = "name")]
    pub name: String,
    /// Settings configured on the Azure OpenAI integration account.
    #[serde(rename = "settings")]
    pub settings: crate::datadogV2::model::AzureOpenAIIntegrationAccountSettingsResponse,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AzureOpenAIIntegrationAccountResponseAttributes {
    pub fn new(
        name: String,
        settings: crate::datadogV2::model::AzureOpenAIIntegrationAccountSettingsResponse,
    ) -> AzureOpenAIIntegrationAccountResponseAttributes {
        AzureOpenAIIntegrationAccountResponseAttributes {
            authentication: None,
            name,
            settings,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn authentication(
        mut self,
        value: crate::datadogV2::model::AzureOpenAIIntegrationAccountAuthenticationResponse,
    ) -> Self {
        self.authentication = Some(value);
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

impl<'de> Deserialize<'de> for AzureOpenAIIntegrationAccountResponseAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AzureOpenAIIntegrationAccountResponseAttributesVisitor;
        impl<'a> Visitor<'a> for AzureOpenAIIntegrationAccountResponseAttributesVisitor {
            type Value = AzureOpenAIIntegrationAccountResponseAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut authentication: Option<
                    crate::datadogV2::model::AzureOpenAIIntegrationAccountAuthenticationResponse,
                > = None;
                let mut name: Option<String> = None;
                let mut settings: Option<
                    crate::datadogV2::model::AzureOpenAIIntegrationAccountSettingsResponse,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "authentication" => {
                            if v.is_null() {
                                continue;
                            }
                            authentication =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _authentication) = authentication {
                                match _authentication {
                                    crate::datadogV2::model::AzureOpenAIIntegrationAccountAuthenticationResponse::UnparsedObject(_authentication) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "settings" => {
                            settings = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let settings = settings.ok_or_else(|| M::Error::missing_field("settings"))?;

                let content = AzureOpenAIIntegrationAccountResponseAttributes {
                    authentication,
                    name,
                    settings,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AzureOpenAIIntegrationAccountResponseAttributesVisitor)
    }
}
