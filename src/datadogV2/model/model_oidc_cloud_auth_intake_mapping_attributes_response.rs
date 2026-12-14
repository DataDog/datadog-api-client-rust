// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Stored Custom OIDC intake mapping attributes.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OIDCCloudAuthIntakeMappingAttributesResponse {
    /// Workload capabilities enabled on the intake mapping. Supported values are `par_enrollment` (Private Action Runner enrollment; adding or removing it requires the `on_prem_runner_write` permission in addition to the permission to edit the mapping) and `remote_config` (ordinary Agent Remote Configuration, distinct from Remote Configuration Secrets; adding or removing it requires the permission to edit the mapping only). Private Action Runner requires Remote Configuration, so include `remote_config` when enabling `par_enrollment`. Removing a capability stops new workload token issuance for that capability once observed, while already-issued workload tokens for that capability remain valid until expiry (up to 5 minutes). If you omit this field when you create a mapping, no capabilities are enabled. The API rejects unknown and duplicate values.
    #[serde(rename = "capabilities")]
    pub capabilities: Option<Vec<String>>,
    /// Claim conditions that a token must match. A mapping uses either `claim_matchers` or `identity_pattern`.
    #[serde(rename = "claim_matchers")]
    pub claim_matchers: Option<Vec<crate::datadogV2::model::OIDCCloudAuthClaimMatcher>>,
    /// Time the configuration was created.
    #[serde(rename = "created_at")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// UUID of the user who created the configuration.
    #[serde(rename = "created_by")]
    pub created_by: Option<uuid::Uuid>,
    /// Legacy glob pattern matched against the provider identity claim. A mapping uses either
    /// `identity_pattern` or `claim_matchers`.
    #[serde(rename = "identity_pattern")]
    pub identity_pattern: Option<String>,
    /// UUID of the registered Custom OIDC provider.
    #[serde(rename = "provider_id")]
    pub provider_id: Option<uuid::Uuid>,
    /// Time the configuration was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// UUID of the user who last updated the configuration.
    #[serde(rename = "updated_by")]
    pub updated_by: Option<uuid::Uuid>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OIDCCloudAuthIntakeMappingAttributesResponse {
    pub fn new() -> OIDCCloudAuthIntakeMappingAttributesResponse {
        OIDCCloudAuthIntakeMappingAttributesResponse {
            capabilities: None,
            claim_matchers: None,
            created_at: None,
            created_by: None,
            identity_pattern: None,
            provider_id: None,
            updated_at: None,
            updated_by: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn capabilities(mut self, value: Vec<String>) -> Self {
        self.capabilities = Some(value);
        self
    }

    pub fn claim_matchers(
        mut self,
        value: Vec<crate::datadogV2::model::OIDCCloudAuthClaimMatcher>,
    ) -> Self {
        self.claim_matchers = Some(value);
        self
    }

    pub fn created_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: uuid::Uuid) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn identity_pattern(mut self, value: String) -> Self {
        self.identity_pattern = Some(value);
        self
    }

    pub fn provider_id(mut self, value: uuid::Uuid) -> Self {
        self.provider_id = Some(value);
        self
    }

    pub fn updated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn updated_by(mut self, value: uuid::Uuid) -> Self {
        self.updated_by = Some(value);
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

impl Default for OIDCCloudAuthIntakeMappingAttributesResponse {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OIDCCloudAuthIntakeMappingAttributesResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OIDCCloudAuthIntakeMappingAttributesResponseVisitor;
        impl<'a> Visitor<'a> for OIDCCloudAuthIntakeMappingAttributesResponseVisitor {
            type Value = OIDCCloudAuthIntakeMappingAttributesResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut capabilities: Option<Vec<String>> = None;
                let mut claim_matchers: Option<
                    Vec<crate::datadogV2::model::OIDCCloudAuthClaimMatcher>,
                > = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<uuid::Uuid> = None;
                let mut identity_pattern: Option<String> = None;
                let mut provider_id: Option<uuid::Uuid> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut updated_by: Option<uuid::Uuid> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "capabilities" => {
                            if v.is_null() {
                                continue;
                            }
                            capabilities =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "claim_matchers" => {
                            if v.is_null() {
                                continue;
                            }
                            claim_matchers =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            if v.is_null() {
                                continue;
                            }
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "identity_pattern" => {
                            if v.is_null() {
                                continue;
                            }
                            identity_pattern =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provider_id" => {
                            if v.is_null() {
                                continue;
                            }
                            provider_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = OIDCCloudAuthIntakeMappingAttributesResponse {
                    capabilities,
                    claim_matchers,
                    created_at,
                    created_by,
                    identity_pattern,
                    provider_id,
                    updated_at,
                    updated_by,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OIDCCloudAuthIntakeMappingAttributesResponseVisitor)
    }
}
