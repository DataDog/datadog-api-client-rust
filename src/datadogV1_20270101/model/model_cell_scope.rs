// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Specifies a computation scope targeting a specific retention cell (cohort/return-period combination).
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CellScope {
    /// Cell Scope Cohort Target.
    #[serde(rename = "cohort_target")]
    pub cohort_target: crate::datadogV1_20270101::model::CellScopeCohortTarget,
    /// Cell Scope Return Period Target.
    #[serde(rename = "return_period_target")]
    pub return_period_target: crate::datadogV1_20270101::model::CellScopeReturnPeriodTarget,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::CellScopeType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CellScope {
    pub fn new(
        cohort_target: crate::datadogV1_20270101::model::CellScopeCohortTarget,
        return_period_target: crate::datadogV1_20270101::model::CellScopeReturnPeriodTarget,
        type_: crate::datadogV1_20270101::model::CellScopeType,
    ) -> CellScope {
        CellScope {
            cohort_target,
            return_period_target,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for CellScope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CellScopeVisitor;
        impl<'a> Visitor<'a> for CellScopeVisitor {
            type Value = CellScope;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cohort_target: Option<
                    crate::datadogV1_20270101::model::CellScopeCohortTarget,
                > = None;
                let mut return_period_target: Option<
                    crate::datadogV1_20270101::model::CellScopeReturnPeriodTarget,
                > = None;
                let mut type_: Option<crate::datadogV1_20270101::model::CellScopeType> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cohort_target" => {
                            cohort_target =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _cohort_target) = cohort_target {
                                match _cohort_target {
                                    crate::datadogV1_20270101::model::CellScopeCohortTarget::UnparsedObject(_cohort_target) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "return_period_target" => {
                            return_period_target =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::CellScopeType::UnparsedObject(_type_) => {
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
                let cohort_target =
                    cohort_target.ok_or_else(|| M::Error::missing_field("cohort_target"))?;
                let return_period_target = return_period_target
                    .ok_or_else(|| M::Error::missing_field("return_period_target"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = CellScope {
                    cohort_target,
                    return_period_target,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CellScopeVisitor)
    }
}
