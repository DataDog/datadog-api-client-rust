// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for using `verdict` to create feedback on a deployment gate evaluation or one of its rule evaluations.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes {
    /// Optional free-text explanation for the verdict. The comment must be 2000 characters or fewer and must not contain NUL characters.
    #[serde(rename = "comment")]
    pub comment: Option<String>,
    /// Notification context associated with the feedback.
    /// - `blocking`: A blocking gate evaluation failure.
    /// - `dry_run`: A gate evaluated in dry-run mode.
    /// - `shadow`: A shadow rule evaluation.
    /// - `dry_run_rule_failure`: A dry-run rule failure on an evaluation where the gate itself did not fail.
    #[serde(rename = "notification_kind")]
    pub notification_kind: Option<crate::datadogV2::model::DeploymentGateFeedbackNotificationKind>,
    /// Rule evaluation UUID belonging to the gate evaluation. Omit for gate-level feedback.
    #[serde(rename = "rule_evaluation_id")]
    pub rule_evaluation_id: Option<uuid::Uuid>,
    /// User verdict on whether the gate or rule evaluation outcome was correct.
    /// - `correct`: The evaluation outcome was accurate.
    /// - `incorrect`: The evaluation outcome was wrong (for example, a false positive or false negative).
    #[serde(rename = "verdict")]
    pub verdict: crate::datadogV2::model::DeploymentGateFeedbackVerdict,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes {
    pub fn new(
        verdict: crate::datadogV2::model::DeploymentGateFeedbackVerdict,
    ) -> CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes {
        CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes {
            comment: None,
            notification_kind: None,
            rule_evaluation_id: None,
            verdict,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn comment(mut self, value: String) -> Self {
        self.comment = Some(value);
        self
    }

    pub fn notification_kind(
        mut self,
        value: crate::datadogV2::model::DeploymentGateFeedbackNotificationKind,
    ) -> Self {
        self.notification_kind = Some(value);
        self
    }

    pub fn rule_evaluation_id(mut self, value: uuid::Uuid) -> Self {
        self.rule_evaluation_id = Some(value);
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

impl<'de> Deserialize<'de> for CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CreateDeploymentGateEvaluationFeedbackWithVerdictAttributesVisitor;
        impl<'a> Visitor<'a> for CreateDeploymentGateEvaluationFeedbackWithVerdictAttributesVisitor {
            type Value = CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut comment: Option<String> = None;
                let mut notification_kind: Option<
                    crate::datadogV2::model::DeploymentGateFeedbackNotificationKind,
                > = None;
                let mut rule_evaluation_id: Option<uuid::Uuid> = None;
                let mut verdict: Option<crate::datadogV2::model::DeploymentGateFeedbackVerdict> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "comment" => {
                            if v.is_null() {
                                continue;
                            }
                            comment = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notification_kind" => {
                            if v.is_null() {
                                continue;
                            }
                            notification_kind =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _notification_kind) = notification_kind {
                                match _notification_kind {
                                    crate::datadogV2::model::DeploymentGateFeedbackNotificationKind::UnparsedObject(_notification_kind) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "rule_evaluation_id" => {
                            if v.is_null() {
                                continue;
                            }
                            rule_evaluation_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "verdict" => {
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
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let verdict = verdict.ok_or_else(|| M::Error::missing_field("verdict"))?;

                let content = CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes {
                    comment,
                    notification_kind,
                    rule_evaluation_id,
                    verdict,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(CreateDeploymentGateEvaluationFeedbackWithVerdictAttributesVisitor)
    }
}
