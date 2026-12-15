// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an Error Tracking skip reason.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ErrorTrackingSkipReasonAttributes {
    /// Category of the skip reason.
    #[serde(rename = "category")]
    pub category: String,
    /// Explanations for a skip reason, keyed by source.
    #[serde(rename = "explanations")]
    pub explanations: std::collections::BTreeMap<
        String,
        crate::datadogV2::model::ErrorTrackingSkipReasonExplanation,
    >,
    /// Error Tracking settings page where you manage the skip reason.
    #[serde(rename = "managed_in")]
    pub managed_in: Option<crate::datadogV2::model::ErrorTrackingSkipReasonManagedIn>,
    /// Whether the skip reason indicates a problem to fix or expected behavior.
    #[serde(rename = "severity")]
    pub severity: crate::datadogV2::model::ErrorTrackingSkipReasonSeverity,
    /// Human-readable title of the skip reason.
    #[serde(rename = "title")]
    pub title: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ErrorTrackingSkipReasonAttributes {
    pub fn new(
        category: String,
        explanations: std::collections::BTreeMap<
            String,
            crate::datadogV2::model::ErrorTrackingSkipReasonExplanation,
        >,
        severity: crate::datadogV2::model::ErrorTrackingSkipReasonSeverity,
        title: String,
    ) -> ErrorTrackingSkipReasonAttributes {
        ErrorTrackingSkipReasonAttributes {
            category,
            explanations,
            managed_in: None,
            severity,
            title,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn managed_in(
        mut self,
        value: crate::datadogV2::model::ErrorTrackingSkipReasonManagedIn,
    ) -> Self {
        self.managed_in = Some(value);
        self
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for ErrorTrackingSkipReasonAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ErrorTrackingSkipReasonAttributesVisitor;
        impl<'a> Visitor<'a> for ErrorTrackingSkipReasonAttributesVisitor {
            type Value = ErrorTrackingSkipReasonAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<String> = None;
                let mut explanations: Option<
                    std::collections::BTreeMap<
                        String,
                        crate::datadogV2::model::ErrorTrackingSkipReasonExplanation,
                    >,
                > = None;
                let mut managed_in: Option<
                    crate::datadogV2::model::ErrorTrackingSkipReasonManagedIn,
                > = None;
                let mut severity: Option<crate::datadogV2::model::ErrorTrackingSkipReasonSeverity> =
                    None;
                let mut title: Option<String> = None;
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
                        "explanations" => {
                            explanations =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "managed_in" => {
                            if v.is_null() {
                                continue;
                            }
                            managed_in = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _managed_in) = managed_in {
                                match _managed_in {
                                    crate::datadogV2::model::ErrorTrackingSkipReasonManagedIn::UnparsedObject(_managed_in) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "severity" => {
                            severity = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _severity) = severity {
                                match _severity {
                                    crate::datadogV2::model::ErrorTrackingSkipReasonSeverity::UnparsedObject(_severity) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "title" => {
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let category = category.ok_or_else(|| M::Error::missing_field("category"))?;
                let explanations =
                    explanations.ok_or_else(|| M::Error::missing_field("explanations"))?;
                let severity = severity.ok_or_else(|| M::Error::missing_field("severity"))?;
                let title = title.ok_or_else(|| M::Error::missing_field("title"))?;

                let content = ErrorTrackingSkipReasonAttributes {
                    category,
                    explanations,
                    managed_in,
                    severity,
                    title,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ErrorTrackingSkipReasonAttributesVisitor)
    }
}
