// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Change Duration Custom Timeframe.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChangeDurationCustomTimeframe {
    /// Fixed Span2.
    #[serde(rename = "custom_timeframe")]
    pub custom_timeframe: crate::datadogV1_20270101::model::FixedSpan2,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::ChangeDurationCustomTimeframeType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ChangeDurationCustomTimeframe {
    pub fn new(
        custom_timeframe: crate::datadogV1_20270101::model::FixedSpan2,
        type_: crate::datadogV1_20270101::model::ChangeDurationCustomTimeframeType,
    ) -> ChangeDurationCustomTimeframe {
        ChangeDurationCustomTimeframe {
            custom_timeframe,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for ChangeDurationCustomTimeframe {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ChangeDurationCustomTimeframeVisitor;
        impl<'a> Visitor<'a> for ChangeDurationCustomTimeframeVisitor {
            type Value = ChangeDurationCustomTimeframe;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut custom_timeframe: Option<crate::datadogV1_20270101::model::FixedSpan2> =
                    None;
                let mut type_: Option<
                    crate::datadogV1_20270101::model::ChangeDurationCustomTimeframeType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "custom_timeframe" => {
                            custom_timeframe =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::ChangeDurationCustomTimeframeType::UnparsedObject(_type_) => {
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
                let custom_timeframe =
                    custom_timeframe.ok_or_else(|| M::Error::missing_field("custom_timeframe"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = ChangeDurationCustomTimeframe {
                    custom_timeframe,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ChangeDurationCustomTimeframeVisitor)
    }
}
