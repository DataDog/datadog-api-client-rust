// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Toplist Backend Request Apm Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ToplistBackendRequestApmQuery {
    /// Log Query Definition.
    #[serde(rename = "apm_query")]
    pub apm_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    /// Conditional formatting rules.
    #[serde(rename = "conditional_formats")]
    pub conditional_formats: Option<Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ToplistBackendRequestApmQuery {
    pub fn new(
        apm_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    ) -> ToplistBackendRequestApmQuery {
        ToplistBackendRequestApmQuery {
            apm_query,
            conditional_formats: None,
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

impl<'de> Deserialize<'de> for ToplistBackendRequestApmQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ToplistBackendRequestApmQueryVisitor;
        impl<'a> Visitor<'a> for ToplistBackendRequestApmQueryVisitor {
            type Value = ToplistBackendRequestApmQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut apm_query: Option<crate::datadogV1_20270101::model::LogQueryDefinition> =
                    None;
                let mut conditional_formats: Option<
                    Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "apm_query" => {
                            apm_query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "conditional_formats" => {
                            if v.is_null() {
                                continue;
                            }
                            conditional_formats =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let apm_query = apm_query.ok_or_else(|| M::Error::missing_field("apm_query"))?;

                let content = ToplistBackendRequestApmQuery {
                    apm_query,
                    conditional_formats,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ToplistBackendRequestApmQueryVisitor)
    }
}
