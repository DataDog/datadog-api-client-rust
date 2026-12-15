// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Skipped error counts for one source and skip reason.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ErrorTrackingSkippedErrors {
    /// Category of the skip reason.
    #[serde(rename = "category")]
    pub category: String,
    /// Number of skipped errors for this source and reason.
    #[serde(rename = "count")]
    pub count: i64,
    /// Event search query that finds these skipped errors on the source.
    #[serde(rename = "query")]
    pub query: String,
    /// Identifier of the skip reason stored on skipped events.
    #[serde(rename = "reason")]
    pub reason: String,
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

impl ErrorTrackingSkippedErrors {
    pub fn new(
        category: String,
        count: i64,
        query: String,
        reason: String,
        source: crate::datadogV2::model::ErrorTrackingIngestionSource,
        top: crate::datadogV2::model::ErrorTrackingIngestionTop,
    ) -> ErrorTrackingSkippedErrors {
        ErrorTrackingSkippedErrors {
            category,
            count,
            query,
            reason,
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

impl<'de> Deserialize<'de> for ErrorTrackingSkippedErrors {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ErrorTrackingSkippedErrorsVisitor;
        impl<'a> Visitor<'a> for ErrorTrackingSkippedErrorsVisitor {
            type Value = ErrorTrackingSkippedErrors;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<String> = None;
                let mut count: Option<i64> = None;
                let mut query: Option<String> = None;
                let mut reason: Option<String> = None;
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
                        "category" => {
                            category = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reason" => {
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let category = category.ok_or_else(|| M::Error::missing_field("category"))?;
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let reason = reason.ok_or_else(|| M::Error::missing_field("reason"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;
                let top = top.ok_or_else(|| M::Error::missing_field("top"))?;

                let content = ErrorTrackingSkippedErrors {
                    category,
                    count,
                    query,
                    reason,
                    source,
                    top,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ErrorTrackingSkippedErrorsVisitor)
    }
}
