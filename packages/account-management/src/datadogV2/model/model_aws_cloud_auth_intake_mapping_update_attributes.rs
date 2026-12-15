// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes to update on an AWS cloud authentication intake mapping. At least one attribute must be provided.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AWSCloudAuthIntakeMappingUpdateAttributes {
    /// AWS caller ARN pattern allowed to authenticate for telemetry submission. ARN syntax and AWS integration membership are validated by the server. For an assumed role, use the STS assumed-role ARN with a trailing /* wildcard to match its sessions.
    #[serde(rename = "arn_pattern")]
    pub arn_pattern: Option<String>,
    /// Workload capabilities enabled on the intake mapping. Supported values are `par_enrollment` (Private Action Runner enrollment; adding or removing it requires the `on_prem_runner_write` permission in addition to the permission to edit the mapping) and `remote_config` (ordinary Agent Remote Configuration, distinct from Remote Configuration Secrets; adding or removing it requires the permission to edit the mapping only). Private Action Runner requires Remote Configuration, so include `remote_config` when enabling `par_enrollment`. Removing a capability stops new workload token issuance for that capability once observed, while already-issued workload tokens for that capability remain valid until expiry (up to 5 minutes). If you omit this field when you create a mapping, no capabilities are enabled. The API rejects unknown and duplicate values.
    #[serde(rename = "capabilities")]
    pub capabilities: Option<Vec<String>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AWSCloudAuthIntakeMappingUpdateAttributes {
    pub fn new() -> AWSCloudAuthIntakeMappingUpdateAttributes {
        AWSCloudAuthIntakeMappingUpdateAttributes {
            arn_pattern: None,
            capabilities: None,
            _unparsed: false,
        }
    }

    pub fn arn_pattern(mut self, value: String) -> Self {
        self.arn_pattern = Some(value);
        self
    }

    pub fn capabilities(mut self, value: Vec<String>) -> Self {
        self.capabilities = Some(value);
        self
    }
}

impl Default for AWSCloudAuthIntakeMappingUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for AWSCloudAuthIntakeMappingUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AWSCloudAuthIntakeMappingUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for AWSCloudAuthIntakeMappingUpdateAttributesVisitor {
            type Value = AWSCloudAuthIntakeMappingUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut arn_pattern: Option<String> = None;
                let mut capabilities: Option<Vec<String>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "arn_pattern" => {
                            if v.is_null() {
                                continue;
                            }
                            arn_pattern =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "capabilities" => {
                            if v.is_null() {
                                continue;
                            }
                            capabilities =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = AWSCloudAuthIntakeMappingUpdateAttributes {
                    arn_pattern,
                    capabilities,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AWSCloudAuthIntakeMappingUpdateAttributesVisitor)
    }
}
