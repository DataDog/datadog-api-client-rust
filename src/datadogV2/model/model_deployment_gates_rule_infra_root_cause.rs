// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Failing infrastructure that caused a Bits Deployment Analysis rule failure.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeploymentGatesRuleInfraRootCause {
    /// The failing infrastructure, as a Datadog tag.
    #[serde(rename = "resource")]
    pub resource: String,
    /// The type identifier for an infrastructure root cause.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::DeploymentGatesRuleInfraRootCauseType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DeploymentGatesRuleInfraRootCause {
    pub fn new(
        resource: String,
        type_: crate::datadogV2::model::DeploymentGatesRuleInfraRootCauseType,
    ) -> DeploymentGatesRuleInfraRootCause {
        DeploymentGatesRuleInfraRootCause {
            resource,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for DeploymentGatesRuleInfraRootCause {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DeploymentGatesRuleInfraRootCauseVisitor;
        impl<'a> Visitor<'a> for DeploymentGatesRuleInfraRootCauseVisitor {
            type Value = DeploymentGatesRuleInfraRootCause;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut resource: Option<String> = None;
                let mut type_: Option<
                    crate::datadogV2::model::DeploymentGatesRuleInfraRootCauseType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "resource" => {
                            resource = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::DeploymentGatesRuleInfraRootCauseType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let resource = resource.ok_or_else(|| M::Error::missing_field("resource"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = DeploymentGatesRuleInfraRootCause {
                    resource,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DeploymentGatesRuleInfraRootCauseVisitor)
    }
}
