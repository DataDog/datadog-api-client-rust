// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// An evaluation metric associated with an Agent Observability span.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsSpanEvaluationMetric {
    /// Action taken based on the evaluation result.
    #[serde(rename = "action")]
    pub action: Option<String>,
    /// Assessment result (e.g., pass or fail).
    #[serde(rename = "assessment")]
    pub assessment: Option<String>,
    /// Error information for an evaluation that failed or was skipped.
    #[serde(rename = "error")]
    pub error: Option<crate::datadogV2::model::LLMObsSpanEvaluationMetricError>,
    /// Type of the evaluation metric (e.g., score, categorical, boolean).
    #[serde(rename = "eval_metric_type")]
    pub eval_metric_type: Option<String>,
    /// Granularity of the evaluation (e.g., span, trace, session).
    #[serde(rename = "eval_scope")]
    pub eval_scope: Option<String>,
    /// Version of the custom evaluator configuration that produced this result.
    #[serde(rename = "eval_version")]
    pub eval_version: Option<String>,
    /// Whether a higher numeric score is better. Absent when the metric has no score direction.
    #[serde(rename = "higher_is_better")]
    pub higher_is_better: Option<bool>,
    /// Raw output from the LLM call used to determine the evaluation result.
    #[serde(rename = "llm_output")]
    pub llm_output: Option<String>,
    /// Arbitrary JSON data associated with the evaluation.
    #[serde(rename = "metadata")]
    pub metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Human-readable reasoning for the evaluation result.
    #[serde(rename = "reasoning")]
    pub reasoning: Option<String>,
    /// Status of the evaluation execution.
    #[serde(rename = "status")]
    pub status: Option<String>,
    /// Tags associated with the evaluation metric.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// Value of the evaluation result.
    #[serde(rename = "value")]
    pub value: Option<serde_json::Value>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsSpanEvaluationMetric {
    pub fn new() -> LLMObsSpanEvaluationMetric {
        LLMObsSpanEvaluationMetric {
            action: None,
            assessment: None,
            error: None,
            eval_metric_type: None,
            eval_scope: None,
            eval_version: None,
            higher_is_better: None,
            llm_output: None,
            metadata: None,
            reasoning: None,
            status: None,
            tags: None,
            value: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn action(mut self, value: String) -> Self {
        self.action = Some(value);
        self
    }

    pub fn assessment(mut self, value: String) -> Self {
        self.assessment = Some(value);
        self
    }

    pub fn error(
        mut self,
        value: crate::datadogV2::model::LLMObsSpanEvaluationMetricError,
    ) -> Self {
        self.error = Some(value);
        self
    }

    pub fn eval_metric_type(mut self, value: String) -> Self {
        self.eval_metric_type = Some(value);
        self
    }

    pub fn eval_scope(mut self, value: String) -> Self {
        self.eval_scope = Some(value);
        self
    }

    pub fn eval_version(mut self, value: String) -> Self {
        self.eval_version = Some(value);
        self
    }

    pub fn higher_is_better(mut self, value: bool) -> Self {
        self.higher_is_better = Some(value);
        self
    }

    pub fn llm_output(mut self, value: String) -> Self {
        self.llm_output = Some(value);
        self
    }

    pub fn metadata(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn reasoning(mut self, value: String) -> Self {
        self.reasoning = Some(value);
        self
    }

    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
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

impl Default for LLMObsSpanEvaluationMetric {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for LLMObsSpanEvaluationMetric {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsSpanEvaluationMetricVisitor;
        impl<'a> Visitor<'a> for LLMObsSpanEvaluationMetricVisitor {
            type Value = LLMObsSpanEvaluationMetric;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action: Option<String> = None;
                let mut assessment: Option<String> = None;
                let mut error: Option<crate::datadogV2::model::LLMObsSpanEvaluationMetricError> =
                    None;
                let mut eval_metric_type: Option<String> = None;
                let mut eval_scope: Option<String> = None;
                let mut eval_version: Option<String> = None;
                let mut higher_is_better: Option<bool> = None;
                let mut llm_output: Option<String> = None;
                let mut metadata: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut reasoning: Option<String> = None;
                let mut status: Option<String> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut value: Option<serde_json::Value> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "action" => {
                            if v.is_null() {
                                continue;
                            }
                            action = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "assessment" => {
                            if v.is_null() {
                                continue;
                            }
                            assessment = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "error" => {
                            if v.is_null() {
                                continue;
                            }
                            error = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "eval_metric_type" => {
                            if v.is_null() {
                                continue;
                            }
                            eval_metric_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "eval_scope" => {
                            if v.is_null() {
                                continue;
                            }
                            eval_scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "eval_version" => {
                            if v.is_null() {
                                continue;
                            }
                            eval_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "higher_is_better" => {
                            if v.is_null() {
                                continue;
                            }
                            higher_is_better =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "llm_output" => {
                            if v.is_null() {
                                continue;
                            }
                            llm_output = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metadata" => {
                            if v.is_null() {
                                continue;
                            }
                            metadata = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reasoning" => {
                            if v.is_null() {
                                continue;
                            }
                            reasoning = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            if v.is_null() {
                                continue;
                            }
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = LLMObsSpanEvaluationMetric {
                    action,
                    assessment,
                    error,
                    eval_metric_type,
                    eval_scope,
                    eval_version,
                    higher_is_better,
                    llm_output,
                    metadata,
                    reasoning,
                    status,
                    tags,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsSpanEvaluationMetricVisitor)
    }
}
