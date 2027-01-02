// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Toplist Backend Request Network Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ToplistBackendRequestNetworkQuery {
    /// Conditional formatting rules.
    #[serde(rename = "conditional_formats")]
    pub conditional_formats: Option<Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>>,
    /// Log Query Definition.
    #[serde(rename = "network_query")]
    pub network_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ToplistBackendRequestNetworkQuery {
    pub fn new(
        network_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    ) -> ToplistBackendRequestNetworkQuery {
        ToplistBackendRequestNetworkQuery {
            conditional_formats: None,
            network_query,
            _unparsed: false,
        }
    }

    pub fn conditional_formats(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
    ) -> Self {
        self.conditional_formats = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for ToplistBackendRequestNetworkQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ToplistBackendRequestNetworkQueryVisitor;
        impl<'a> Visitor<'a> for ToplistBackendRequestNetworkQueryVisitor {
            type Value = ToplistBackendRequestNetworkQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut conditional_formats: Option<
                    Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
                > = None;
                let mut network_query: Option<
                    crate::datadogV1_20270101::model::LogQueryDefinition,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "conditional_formats" => {
                            if v.is_null() {
                                continue;
                            }
                            conditional_formats =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "network_query" => {
                            network_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let network_query =
                    network_query.ok_or_else(|| M::Error::missing_field("network_query"))?;

                let content = ToplistBackendRequestNetworkQuery {
                    conditional_formats,
                    network_query,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ToplistBackendRequestNetworkQueryVisitor)
    }
}
