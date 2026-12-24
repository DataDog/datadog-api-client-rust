// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Apm Recommendations Stream Group By.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApmRecommendationsStreamGroupBy {
    /// The Software Catalog tag key.
    #[serde(rename = "key")]
    pub key: String,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::ApmRecommendationsStreamGroupByType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApmRecommendationsStreamGroupBy {
    pub fn new(
        key: String,
        type_: crate::datadogV1_20270101::model::ApmRecommendationsStreamGroupByType,
    ) -> ApmRecommendationsStreamGroupBy {
        ApmRecommendationsStreamGroupBy {
            key,
            type_,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for ApmRecommendationsStreamGroupBy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApmRecommendationsStreamGroupByVisitor;
        impl<'a> Visitor<'a> for ApmRecommendationsStreamGroupByVisitor {
            type Value = ApmRecommendationsStreamGroupBy;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut key: Option<String> = None;
                let mut type_: Option<
                    crate::datadogV1_20270101::model::ApmRecommendationsStreamGroupByType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "key" => {
                            key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::ApmRecommendationsStreamGroupByType::UnparsedObject(_type_) => {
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
                let key = key.ok_or_else(|| M::Error::missing_field("key"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = ApmRecommendationsStreamGroupBy {
                    key,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApmRecommendationsStreamGroupByVisitor)
    }
}
