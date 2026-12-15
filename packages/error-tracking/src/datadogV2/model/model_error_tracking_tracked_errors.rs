// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Tracked error counts for one source.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ErrorTrackingTrackedErrors {
    /// Number of tracked errors for this source.
    #[serde(rename = "count")]
    pub count: i64,
    /// Event search query that finds these tracked errors on the source.
    #[serde(rename = "query")]
    pub query: String,
    /// Error Tracking ingestion source.
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::ErrorTrackingIngestionSource,
    /// Top breakdown of where errors come from.
    #[serde(rename = "top")]
    pub top: crate::datadogV2::model::ErrorTrackingIngestionTop,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ErrorTrackingTrackedErrors {
    pub fn new(
        count: i64,
        query: String,
        source: crate::datadogV2::model::ErrorTrackingIngestionSource,
        top: crate::datadogV2::model::ErrorTrackingIngestionTop,
    ) -> ErrorTrackingTrackedErrors {
        ErrorTrackingTrackedErrors {
            count,
            query,
            source,
            top,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for ErrorTrackingTrackedErrors {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ErrorTrackingTrackedErrorsVisitor;
        impl<'a> Visitor<'a> for ErrorTrackingTrackedErrorsVisitor {
            type Value = ErrorTrackingTrackedErrors;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut count: Option<i64> = None;
                let mut query: Option<String> = None;
                let mut source: Option<crate::datadogV2::model::ErrorTrackingIngestionSource> =
                    None;
                let mut top: Option<crate::datadogV2::model::ErrorTrackingIngestionTop> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::ErrorTrackingIngestionSource::UnparsedObject(_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "top" => {
                            top = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;
                let top = top.ok_or_else(|| M::Error::missing_field("top"))?;

                let content = ErrorTrackingTrackedErrors {
                    count,
                    query,
                    source,
                    top,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ErrorTrackingTrackedErrorsVisitor)
    }
}
