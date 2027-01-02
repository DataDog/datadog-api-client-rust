// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a deployment gate evaluation feedback record.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeploymentGateFeedbackAttributes {
    /// Derived classification from the outcome and verdict (`true_positive`, `false_positive`, `true_negative`,
    /// or `false_negative`). Empty on legacy records without an outcome snapshot.
    #[serde(rename = "classification")]
    pub classification: String,
    /// Free-text comment provided with the feedback. Empty when no comment was supplied.
    #[serde(rename = "comment")]
    pub comment: String,
    /// Whether the evaluated gate or rule was running in dry-run mode.
    #[serde(rename = "dry_run")]
    pub dry_run: bool,
    /// Environment evaluated by the deployment gate.
    #[serde(rename = "env")]
    pub env: String,
    /// Gate evaluation UUID that this feedback targets.
    #[serde(rename = "gate_evaluation_id")]
    pub gate_evaluation_id: uuid::Uuid,
    /// Configured deployment gate UUID. Null for just-in-time evaluations.
    #[serialize_always]
    #[serde(rename = "gate_id")]
    pub gate_id: Option<uuid::Uuid>,
    /// Whether the feedback was submitted by the authenticated user. Only the author can edit their feedback.
    #[serde(rename = "is_own")]
    pub is_own: bool,
    /// Notification context associated with the feedback.
    /// - `blocking`: A blocking gate evaluation failure.
    /// - `dry_run`: A gate evaluated in dry-run mode.
    /// - `shadow`: A shadow rule evaluation.
    /// - `dry_run_rule_failure`: A dry-run rule failure on an evaluation where the gate itself did not fail.
    #[serde(rename = "notification_kind")]
    pub notification_kind: crate::datadogV2::model::DeploymentGateFeedbackNotificationKind,
    /// Recorded evaluation outcome at the time of feedback (`pass` or `fail`, or empty on legacy records without
    /// an outcome snapshot).
    #[serde(rename = "outcome_status")]
    pub outcome_status: String,
    /// Timestamp when the feedback was created.
    #[serde(rename = "responded_at")]
    pub responded_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the Datadog user who submitted the feedback.
    #[serde(rename = "responder_uuid")]
    pub responder_uuid: uuid::Uuid,
    /// Rule evaluation UUID for per-rule feedback. Null for gate-level feedback.
    #[serialize_always]
    #[serde(rename = "rule_evaluation_id")]
    pub rule_evaluation_id: Option<uuid::Uuid>,
    /// Configured deployment rule UUID. Null for gate-level feedback or just-in-time rule evaluations.
    #[serialize_always]
    #[serde(rename = "rule_id")]
    pub rule_id: Option<uuid::Uuid>,
    /// Rule type for per-rule feedback (for example, `monitor`, `faulty_deployment_detection`, or
    /// `bits_deployment_analysis`). Empty for gate-level feedback.
    #[serde(rename = "rule_type")]
    pub rule_type: String,
    /// Service evaluated by the deployment gate.
    #[serde(rename = "service")]
    pub service: String,
    /// Timestamp when the feedback was last updated. Null if never updated.
    #[serialize_always]
    #[serde(rename = "updated_at")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// User verdict on whether the gate or rule evaluation outcome was correct.
    /// - `correct`: The evaluation outcome was accurate.
    /// - `incorrect`: The evaluation outcome was wrong (for example, a false positive or false negative).
    #[serde(rename = "verdict")]
    pub verdict: crate::datadogV2::model::DeploymentGateFeedbackVerdict,
    /// Evaluated deployment version. Empty when no version was provided.
    #[serde(rename = "version")]
    pub version: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DeploymentGateFeedbackAttributes {
    pub fn new(
        classification: String,
        comment: String,
        dry_run: bool,
        env: String,
        gate_evaluation_id: uuid::Uuid,
        gate_id: Option<uuid::Uuid>,
        is_own: bool,
        notification_kind: crate::datadogV2::model::DeploymentGateFeedbackNotificationKind,
        outcome_status: String,
        responded_at: chrono::DateTime<chrono::Utc>,
        responder_uuid: uuid::Uuid,
        rule_evaluation_id: Option<uuid::Uuid>,
        rule_id: Option<uuid::Uuid>,
        rule_type: String,
        service: String,
        updated_at: Option<chrono::DateTime<chrono::Utc>>,
        verdict: crate::datadogV2::model::DeploymentGateFeedbackVerdict,
        version: String,
    ) -> DeploymentGateFeedbackAttributes {
        DeploymentGateFeedbackAttributes {
            classification,
            comment,
            dry_run,
            env,
            gate_evaluation_id,
            gate_id,
            is_own,
            notification_kind,
            outcome_status,
            responded_at,
            responder_uuid,
            rule_evaluation_id,
            rule_id,
            rule_type,
            service,
            updated_at,
            verdict,
            version,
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

impl<'de> Deserialize<'de> for DeploymentGateFeedbackAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DeploymentGateFeedbackAttributesVisitor;
        impl<'a> Visitor<'a> for DeploymentGateFeedbackAttributesVisitor {
            type Value = DeploymentGateFeedbackAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut classification: Option<String> = None;
                let mut comment: Option<String> = None;
                let mut dry_run: Option<bool> = None;
                let mut env: Option<String> = None;
                let mut gate_evaluation_id: Option<uuid::Uuid> = None;
                let mut gate_id: Option<Option<uuid::Uuid>> = None;
                let mut is_own: Option<bool> = None;
                let mut notification_kind: Option<
                    crate::datadogV2::model::DeploymentGateFeedbackNotificationKind,
                > = None;
                let mut outcome_status: Option<String> = None;
                let mut responded_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut responder_uuid: Option<uuid::Uuid> = None;
                let mut rule_evaluation_id: Option<Option<uuid::Uuid>> = None;
                let mut rule_id: Option<Option<uuid::Uuid>> = None;
                let mut rule_type: Option<String> = None;
                let mut service: Option<String> = None;
                let mut updated_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut verdict: Option<crate::datadogV2::model::DeploymentGateFeedbackVerdict> =
                    None;
                let mut version: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "classification" => {
                            classification =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "comment" => {
                            comment = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dry_run" => {
                            dry_run = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "env" => {
                            env = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gate_evaluation_id" => {
                            gate_evaluation_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "gate_id" => {
                            gate_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_own" => {
                            is_own = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notification_kind" => {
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
                        "outcome_status" => {
                            outcome_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "responded_at" => {
                            responded_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "responder_uuid" => {
                            responder_uuid =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_evaluation_id" => {
                            rule_evaluation_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_id" => {
                            rule_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_type" => {
                            rule_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "service" => {
                            service = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let classification =
                    classification.ok_or_else(|| M::Error::missing_field("classification"))?;
                let comment = comment.ok_or_else(|| M::Error::missing_field("comment"))?;
                let dry_run = dry_run.ok_or_else(|| M::Error::missing_field("dry_run"))?;
                let env = env.ok_or_else(|| M::Error::missing_field("env"))?;
                let gate_evaluation_id = gate_evaluation_id
                    .ok_or_else(|| M::Error::missing_field("gate_evaluation_id"))?;
                let gate_id = gate_id.ok_or_else(|| M::Error::missing_field("gate_id"))?;
                let is_own = is_own.ok_or_else(|| M::Error::missing_field("is_own"))?;
                let notification_kind = notification_kind
                    .ok_or_else(|| M::Error::missing_field("notification_kind"))?;
                let outcome_status =
                    outcome_status.ok_or_else(|| M::Error::missing_field("outcome_status"))?;
                let responded_at =
                    responded_at.ok_or_else(|| M::Error::missing_field("responded_at"))?;
                let responder_uuid =
                    responder_uuid.ok_or_else(|| M::Error::missing_field("responder_uuid"))?;
                let rule_evaluation_id = rule_evaluation_id
                    .ok_or_else(|| M::Error::missing_field("rule_evaluation_id"))?;
                let rule_id = rule_id.ok_or_else(|| M::Error::missing_field("rule_id"))?;
                let rule_type = rule_type.ok_or_else(|| M::Error::missing_field("rule_type"))?;
                let service = service.ok_or_else(|| M::Error::missing_field("service"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;
                let verdict = verdict.ok_or_else(|| M::Error::missing_field("verdict"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = DeploymentGateFeedbackAttributes {
                    classification,
                    comment,
                    dry_run,
                    env,
                    gate_evaluation_id,
                    gate_id,
                    is_own,
                    notification_kind,
                    outcome_status,
                    responded_at,
                    responder_uuid,
                    rule_evaluation_id,
                    rule_id,
                    rule_type,
                    service,
                    updated_at,
                    verdict,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DeploymentGateFeedbackAttributesVisitor)
    }
}
