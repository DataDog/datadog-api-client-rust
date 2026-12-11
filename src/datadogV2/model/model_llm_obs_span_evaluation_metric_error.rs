// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Error information for an evaluation that failed or was skipped.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsSpanEvaluationMetricError {
    /// A description of the error. This may include reasons the evaluation was skipped or an error message generated while running the evaluation.
    #[serde(rename = "message")]
    pub message: Option<String>,
    /// The steps required to resolve the error.
    #[serde(rename = "recommended_resolution")]
    pub recommended_resolution: Option<String>,
    /// The stack trace associated with the evaluation error.
    #[serde(rename = "stack")]
    pub stack: Option<String>,
    /// The error category. One of a fixed set of reasons indicating why the evaluation was skipped or failed.
    #[serde(rename = "type")]
    pub type_: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsSpanEvaluationMetricError {
    pub fn new() -> LLMObsSpanEvaluationMetricError {
        LLMObsSpanEvaluationMetricError {
            message: None,
            recommended_resolution: None,
            stack: None,
            type_: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }

    pub fn recommended_resolution(mut self, value: String) -> Self {
        self.recommended_resolution = Some(value);
        self
    }

    pub fn stack(mut self, value: String) -> Self {
        self.stack = Some(value);
        self
    }

    pub fn type_(mut self, value: String) -> Self {
        self.type_ = Some(value);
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

impl Default for LLMObsSpanEvaluationMetricError {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for LLMObsSpanEvaluationMetricError {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsSpanEvaluationMetricErrorVisitor;
        impl<'a> Visitor<'a> for LLMObsSpanEvaluationMetricErrorVisitor {
            type Value = LLMObsSpanEvaluationMetricError;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut message: Option<String> = None;
                let mut recommended_resolution: Option<String> = None;
                let mut stack: Option<String> = None;
                let mut type_: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "message" => {
                            if v.is_null() {
                                continue;
                            }
                            message = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "recommended_resolution" => {
                            if v.is_null() {
                                continue;
                            }
                            recommended_resolution =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "stack" => {
                            if v.is_null() {
                                continue;
                            }
                            stack = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            if v.is_null() {
                                continue;
                            }
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = LLMObsSpanEvaluationMetricError {
                    message,
                    recommended_resolution,
                    stack,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsSpanEvaluationMetricErrorVisitor)
    }
}
