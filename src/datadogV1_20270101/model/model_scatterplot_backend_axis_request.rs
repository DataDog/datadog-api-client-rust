// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Scatterplot Backend Axis Request.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScatterplotBackendAxisRequest {
    /// Widget Aggregator.
    #[serde(rename = "aggregator")]
    pub aggregator: Option<crate::datadogV1_20270101::model::WidgetAggregator>,
    /// Widget query. Deprecated - Use `queries` and `formulas` instead.
    #[serde(rename = "q")]
    pub q: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ScatterplotBackendAxisRequest {
    pub fn new(q: String) -> ScatterplotBackendAxisRequest {
        ScatterplotBackendAxisRequest {
            aggregator: None,
            q,
            _unparsed: false,
        }
    }

    pub fn aggregator(mut self, value: crate::datadogV1_20270101::model::WidgetAggregator) -> Self {
        self.aggregator = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for ScatterplotBackendAxisRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ScatterplotBackendAxisRequestVisitor;
        impl<'a> Visitor<'a> for ScatterplotBackendAxisRequestVisitor {
            type Value = ScatterplotBackendAxisRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut aggregator: Option<crate::datadogV1_20270101::model::WidgetAggregator> =
                    None;
                let mut q: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "aggregator" => {
                            if v.is_null() {
                                continue;
                            }
                            aggregator = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _aggregator) = aggregator {
                                match _aggregator {
                                    crate::datadogV1_20270101::model::WidgetAggregator::UnparsedObject(_aggregator) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "q" => {
                            q = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let q = q.ok_or_else(|| M::Error::missing_field("q"))?;

                let content = ScatterplotBackendAxisRequest {
                    aggregator,
                    q,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ScatterplotBackendAxisRequestVisitor)
    }
}
