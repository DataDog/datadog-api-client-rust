// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for updating existing deployment gate evaluation feedback.
/// At least one of `verdict` (or legacy `feedback`) or `comment` must be provided.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UpdateDeploymentGateEvaluationFeedbackAttributes {
    /// Updated free-text comment. The comment must be 2000 characters or fewer and must not contain NUL characters.
    /// Pass an empty string to clear the existing comment. Omit the field or pass `null` to leave the comment unchanged.
    #[serde(
        rename = "comment",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub comment: Option<Option<String>>,
    /// Legacy feedback alias accepted when `verdict` is omitted.
    /// - `accurate`: Maps to `correct`.
    /// - `false_positive`: Maps to `incorrect`.
    #[serde(rename = "feedback")]
    pub feedback: Option<crate::datadogV2::model::DeploymentGateFeedbackLegacyValue>,
    /// User verdict on whether the gate or rule evaluation outcome was correct.
    /// - `correct`: The evaluation outcome was accurate.
    /// - `incorrect`: The evaluation outcome was wrong (for example, a false positive or false negative).
    #[serde(rename = "verdict")]
    pub verdict: Option<crate::datadogV2::model::DeploymentGateFeedbackVerdict>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl UpdateDeploymentGateEvaluationFeedbackAttributes {
    pub fn new() -> UpdateDeploymentGateEvaluationFeedbackAttributes {
        UpdateDeploymentGateEvaluationFeedbackAttributes {
            comment: None,
            feedback: None,
            verdict: None,
            _unparsed: false,
        }
    }

    pub fn comment(mut self, value: Option<String>) -> Self {
        self.comment = Some(value);
        self
    }

    pub fn feedback(
        mut self,
        value: crate::datadogV2::model::DeploymentGateFeedbackLegacyValue,
    ) -> Self {
        self.feedback = Some(value);
        self
    }

    pub fn verdict(
        mut self,
        value: crate::datadogV2::model::DeploymentGateFeedbackVerdict,
    ) -> Self {
        self.verdict = Some(value);
        self
    }
}

impl Default for UpdateDeploymentGateEvaluationFeedbackAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for UpdateDeploymentGateEvaluationFeedbackAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct UpdateDeploymentGateEvaluationFeedbackAttributesVisitor;
        impl<'a> Visitor<'a> for UpdateDeploymentGateEvaluationFeedbackAttributesVisitor {
            type Value = UpdateDeploymentGateEvaluationFeedbackAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut comment: Option<Option<String>> = None;
                let mut feedback: Option<
                    crate::datadogV2::model::DeploymentGateFeedbackLegacyValue,
                > = None;
                let mut verdict: Option<crate::datadogV2::model::DeploymentGateFeedbackVerdict> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "comment" => {
                            comment = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "feedback" => {
                            if v.is_null() {
                                continue;
                            }
                            feedback = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _feedback) = feedback {
                                match _feedback {
                                    crate::datadogV2::model::DeploymentGateFeedbackLegacyValue::UnparsedObject(_feedback) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "verdict" => {
                            if v.is_null() {
                                continue;
                            }
                            verdict = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _verdict) = verdict {
                                match _verdict {
                                    crate::datadogV2::model::DeploymentGateFeedbackVerdict::UnparsedObject(_verdict) => {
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

                let content = UpdateDeploymentGateEvaluationFeedbackAttributes {
                    comment,
                    feedback,
                    verdict,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(UpdateDeploymentGateEvaluationFeedbackAttributesVisitor)
    }
}
