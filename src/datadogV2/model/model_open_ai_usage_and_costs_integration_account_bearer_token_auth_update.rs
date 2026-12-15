// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Bearer token authentication. Use an admin-scoped OpenAI API key. Project-scoped and standard keys cannot read organization usage or costs. Requests with an invalid key, or with a key that is not an admin key, return a `422` response. Only the provided fields are changed. To keep the stored token, omit `token`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdate {
    /// The authentication method type.
    #[serde(rename = "auth_type")]
    pub auth_type:
        crate::datadogV2::model::OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthType,
    /// An admin-scoped OpenAI API key. Create it on the [Admin keys page](<https://platform.openai.com/settings/organization/admin-keys>) of your OpenAI organization settings. Project-scoped and standard keys cannot read organization usage or costs. Admin keys cannot call model endpoints; to run evaluations in LLM Observability, use the OpenAI Model Inference integration.
    #[serde(rename = "token")]
    pub token: Option<String>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdate {
    pub fn new(
        auth_type: crate::datadogV2::model::OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthType,
    ) -> OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdate {
        OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdate {
            auth_type,
            token: None,
            _unparsed: false,
        }
    }

    pub fn token(mut self, value: String) -> Self {
        self.token = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdateVisitor;
        impl<'a> Visitor<'a> for OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdateVisitor {
            type Value = OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdate;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut auth_type: Option<crate::datadogV2::model::OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthType> = None;
                let mut token: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "auth_type" => {
                            auth_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _auth_type) = auth_type {
                                match _auth_type {
                                    crate::datadogV2::model::OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthType::UnparsedObject(_auth_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "token" => {
                            if v.is_null() {
                                continue;
                            }
                            token = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let auth_type = auth_type.ok_or_else(|| M::Error::missing_field("auth_type"))?;

                let content = OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdate {
                    auth_type,
                    token,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(OpenAIUsageAndCostsIntegrationAccountBearerTokenAuthUpdateVisitor)
    }
}
