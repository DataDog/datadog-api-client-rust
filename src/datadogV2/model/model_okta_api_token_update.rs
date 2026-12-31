// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The definition of the `OktaAPIToken` object.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OktaAPITokenUpdate {
    /// Your [Okta API token](<https://developer.okta.com/docs/guides/create-an-api-token/main/>). Note: don't provide the `SSWS ` prefix.
    #[serde(rename = "api_token")]
    pub api_token: Option<crate::datadogV2::model::OktaAPITokenUpdateApiToken>,
    /// [Locate the domain](<https://developer.okta.com/docs/guides/find-your-domain/main/>) associated with your Okta organization (e.g., `example.okta.com`)
    #[serde(rename = "domain")]
    pub domain: Option<crate::datadogV2::model::OktaAPITokenUpdateDomain>,
    /// The definition of the `OktaAPIToken` object.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::OktaAPITokenType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OktaAPITokenUpdate {
    pub fn new(type_: crate::datadogV2::model::OktaAPITokenType) -> OktaAPITokenUpdate {
        OktaAPITokenUpdate {
            api_token: None,
            domain: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn api_token(mut self, value: crate::datadogV2::model::OktaAPITokenUpdateApiToken) -> Self {
        self.api_token = Some(value);
        self
    }

    pub fn domain(mut self, value: crate::datadogV2::model::OktaAPITokenUpdateDomain) -> Self {
        self.domain = Some(value);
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

impl<'de> Deserialize<'de> for OktaAPITokenUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OktaAPITokenUpdateVisitor;
        impl<'a> Visitor<'a> for OktaAPITokenUpdateVisitor {
            type Value = OktaAPITokenUpdate;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut api_token: Option<crate::datadogV2::model::OktaAPITokenUpdateApiToken> =
                    None;
                let mut domain: Option<crate::datadogV2::model::OktaAPITokenUpdateDomain> = None;
                let mut type_: Option<crate::datadogV2::model::OktaAPITokenType> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "api_token" => {
                            if v.is_null() {
                                continue;
                            }
                            api_token = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _api_token) = api_token {
                                match _api_token {
                                    crate::datadogV2::model::OktaAPITokenUpdateApiToken::UnparsedObject(_api_token) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "domain" => {
                            if v.is_null() {
                                continue;
                            }
                            domain = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _domain) = domain {
                                match _domain {
                                    crate::datadogV2::model::OktaAPITokenUpdateDomain::UnparsedObject(_domain) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::OktaAPITokenType::UnparsedObject(
                                        _type_,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = OktaAPITokenUpdate {
                    api_token,
                    domain,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OktaAPITokenUpdateVisitor)
    }
}
