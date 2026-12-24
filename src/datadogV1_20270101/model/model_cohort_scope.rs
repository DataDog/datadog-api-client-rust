// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Specifies a computation scope targeting an entire cohort (row-level computation).
/// This can be either a specific cohort index or a weighted average of all cohorts.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CohortScope {
    /// Cohort Scope Target.
    #[serde(rename = "target")]
    pub target: crate::datadogV1_20270101::model::CohortScopeTarget,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::CohortScopeType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CohortScope {
    pub fn new(
        target: crate::datadogV1_20270101::model::CohortScopeTarget,
        type_: crate::datadogV1_20270101::model::CohortScopeType,
    ) -> CohortScope {
        CohortScope {
            target,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for CohortScope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CohortScopeVisitor;
        impl<'a> Visitor<'a> for CohortScopeVisitor {
            type Value = CohortScope;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut target: Option<crate::datadogV1_20270101::model::CohortScopeTarget> = None;
                let mut type_: Option<crate::datadogV1_20270101::model::CohortScopeType> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "target" => {
                            target = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _target) = target {
                                match _target {
                                    crate::datadogV1_20270101::model::CohortScopeTarget::UnparsedObject(_target) => {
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
                                    crate::datadogV1_20270101::model::CohortScopeType::UnparsedObject(_type_) => {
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
                let target = target.ok_or_else(|| M::Error::missing_field("target"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = CohortScope {
                    target,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CohortScopeVisitor)
    }
}
