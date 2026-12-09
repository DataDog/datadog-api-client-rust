// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an Error Tracking ingestion summary.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ErrorTrackingIngestionSummaryAttributes {
    /// Skipped error counts per source and skip reason.
    #[serde(rename = "skipped_errors")]
    pub skipped_errors: Vec<crate::datadogV2::model::ErrorTrackingSkippedErrors>,
    /// Tracked error counts per source.
    #[serde(rename = "tracked_errors")]
    pub tracked_errors: Vec<crate::datadogV2::model::ErrorTrackingTrackedErrors>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ErrorTrackingIngestionSummaryAttributes {
    pub fn new(
        skipped_errors: Vec<crate::datadogV2::model::ErrorTrackingSkippedErrors>,
        tracked_errors: Vec<crate::datadogV2::model::ErrorTrackingTrackedErrors>,
    ) -> ErrorTrackingIngestionSummaryAttributes {
        ErrorTrackingIngestionSummaryAttributes {
            skipped_errors,
            tracked_errors,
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

impl<'de> Deserialize<'de> for ErrorTrackingIngestionSummaryAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ErrorTrackingIngestionSummaryAttributesVisitor;
        impl<'a> Visitor<'a> for ErrorTrackingIngestionSummaryAttributesVisitor {
            type Value = ErrorTrackingIngestionSummaryAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut skipped_errors: Option<
                    Vec<crate::datadogV2::model::ErrorTrackingSkippedErrors>,
                > = None;
                let mut tracked_errors: Option<
                    Vec<crate::datadogV2::model::ErrorTrackingTrackedErrors>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "skipped_errors" => {
                            skipped_errors =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tracked_errors" => {
                            tracked_errors =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let skipped_errors =
                    skipped_errors.ok_or_else(|| M::Error::missing_field("skipped_errors"))?;
                let tracked_errors =
                    tracked_errors.ok_or_else(|| M::Error::missing_field("tracked_errors"))?;

                let content = ErrorTrackingIngestionSummaryAttributes {
                    skipped_errors,
                    tracked_errors,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ErrorTrackingIngestionSummaryAttributesVisitor)
    }
}
