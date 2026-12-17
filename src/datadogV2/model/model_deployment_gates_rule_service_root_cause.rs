// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Another service at fault for a Bits Deployment Analysis rule failure.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeploymentGatesRuleServiceRootCause {
    /// The other service at fault, which the deployed service calls or is called by.
    #[serde(rename = "service")]
    pub service: String,
    /// The type identifier for a service root cause.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::DeploymentGatesRuleServiceRootCauseType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DeploymentGatesRuleServiceRootCause {
    pub fn new(
        service: String,
        type_: crate::datadogV2::model::DeploymentGatesRuleServiceRootCauseType,
    ) -> DeploymentGatesRuleServiceRootCause {
        DeploymentGatesRuleServiceRootCause {
            service,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for DeploymentGatesRuleServiceRootCause {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DeploymentGatesRuleServiceRootCauseVisitor;
        impl<'a> Visitor<'a> for DeploymentGatesRuleServiceRootCauseVisitor {
            type Value = DeploymentGatesRuleServiceRootCause;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut service: Option<String> = None;
                let mut type_: Option<
                    crate::datadogV2::model::DeploymentGatesRuleServiceRootCauseType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "service" => {
                            service = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::DeploymentGatesRuleServiceRootCauseType::UnparsedObject(_type_) => {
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
                let service = service.ok_or_else(|| M::Error::missing_field("service"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = DeploymentGatesRuleServiceRootCause {
                    service,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DeploymentGatesRuleServiceRootCauseVisitor)
    }
}
