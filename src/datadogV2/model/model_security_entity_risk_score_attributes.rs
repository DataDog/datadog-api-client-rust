// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an entity risk score.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityEntityRiskScoreAttributes {
    /// Cloud account IDs associated with the entity.
    #[serde(rename = "accountIds")]
    pub account_ids: Vec<String>,
    /// Pre-modifier risk score, before any entity-level multipliers are applied.
    #[serde(rename = "baseRiskScore")]
    pub base_risk_score: Option<f64>,
    /// Number of raw entities collapsed under this resolved identity. Absent on unresolved rows.
    #[serde(rename = "childEntityCount")]
    pub child_entity_count: Option<i64>,
    /// Configuration risks associated with the entity
    #[serde(rename = "configRisks")]
    pub config_risks: crate::datadogV2::model::SecurityEntityConfigRisks,
    /// Metadata about the entity from cloud providers
    #[serde(rename = "entityMetadata")]
    pub entity_metadata: crate::datadogV2::model::SecurityEntityMetadata,
    /// Human-readable name of the entity.
    #[serde(rename = "entityName")]
    pub entity_name: Option<String>,
    /// Cloud providers associated with the entity.
    #[serde(rename = "entityProviders")]
    pub entity_providers: Vec<String>,
    /// Roles associated with the entity.
    #[serde(rename = "entityRoles")]
    pub entity_roles: Option<Vec<String>>,
    /// Sub-types associated with the entity.
    #[serde(rename = "entitySubTypes")]
    pub entity_sub_types: Vec<String>,
    /// Type of the entity (for example, aws_iam_user, aws_ec2_instance).
    #[serde(rename = "entityType")]
    pub entity_type: Option<String>,
    /// All types associated with the entity.
    #[serde(rename = "entityTypes")]
    pub entity_types: Option<Vec<String>>,
    /// Timestamp when the entity was first detected (Unix milliseconds).
    #[serde(rename = "firstDetected")]
    pub first_detected: i64,
    /// Identity-provider attributes associated with the entity.
    /// Every field is optional and only present when the underlying identity source provides it.
    /// Array-valued fields can hold multiple values when several identity sources map to the same entity.
    #[serde(rename = "identityAttributes")]
    pub identity_attributes: Option<crate::datadogV2::model::SecurityEntityIdentityAttributes>,
    /// Title of the most recent signal detected for this entity.
    #[serde(rename = "lastActivityTitle")]
    pub last_activity_title: String,
    /// Timestamp when the entity was last detected (Unix milliseconds).
    #[serde(rename = "lastDetected")]
    pub last_detected: i64,
    /// Grouping key for entities resolved against an identity provider.
    /// Set to the resolved identity (for example, an email address) for grouped rows,
    /// and absent for unresolved entities.
    #[serde(rename = "resolvedEntityID")]
    pub resolved_entity_id: Option<String>,
    /// Human-readable name of the resolved identity, when the row represents a group of entities collapsed under a single identity.
    #[serde(rename = "resolvedEntityName")]
    pub resolved_entity_name: Option<String>,
    /// Identifiers of the cloud resources tied to the entity, collected from its security signals and from its misconfiguration and identity-risk findings. Omitted when the entity has no linked resources.
    #[serde(rename = "resourceIDs")]
    pub resource_i_ds: Option<Vec<String>>,
    /// Current risk score for the entity.
    #[serde(rename = "riskScore")]
    pub risk_score: f64,
    /// Change in risk score compared to previous period.
    #[serde(rename = "riskScoreEvolution")]
    pub risk_score_evolution: f64,
    /// Severity level based on risk score
    #[serde(rename = "severity")]
    pub severity: crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity,
    /// Number of risk-contributing security signals detected for this entity.
    #[serde(rename = "signalsDetected")]
    pub signals_detected: i64,
    /// Names of the top contributing entities, ordered by contribution. Populated only in grouped-mode responses.
    #[serde(rename = "topContributorNames")]
    pub top_contributor_names: Option<Vec<String>>,
    /// Risk scores of the top contributing entities, aligned by index with the top contributor names. Populated only in grouped-mode responses.
    #[serde(rename = "topContributorScores")]
    pub top_contributor_scores: Option<Vec<f64>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityEntityRiskScoreAttributes {
    pub fn new(
        account_ids: Vec<String>,
        config_risks: crate::datadogV2::model::SecurityEntityConfigRisks,
        entity_metadata: crate::datadogV2::model::SecurityEntityMetadata,
        entity_providers: Vec<String>,
        entity_sub_types: Vec<String>,
        first_detected: i64,
        last_activity_title: String,
        last_detected: i64,
        risk_score: f64,
        risk_score_evolution: f64,
        severity: crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity,
        signals_detected: i64,
    ) -> SecurityEntityRiskScoreAttributes {
        SecurityEntityRiskScoreAttributes {
            account_ids,
            base_risk_score: None,
            child_entity_count: None,
            config_risks,
            entity_metadata,
            entity_name: None,
            entity_providers,
            entity_roles: None,
            entity_sub_types,
            entity_type: None,
            entity_types: None,
            first_detected,
            identity_attributes: None,
            last_activity_title,
            last_detected,
            resolved_entity_id: None,
            resolved_entity_name: None,
            resource_i_ds: None,
            risk_score,
            risk_score_evolution,
            severity,
            signals_detected,
            top_contributor_names: None,
            top_contributor_scores: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn base_risk_score(mut self, value: f64) -> Self {
        self.base_risk_score = Some(value);
        self
    }

    pub fn child_entity_count(mut self, value: i64) -> Self {
        self.child_entity_count = Some(value);
        self
    }

    pub fn entity_name(mut self, value: String) -> Self {
        self.entity_name = Some(value);
        self
    }

    pub fn entity_roles(mut self, value: Vec<String>) -> Self {
        self.entity_roles = Some(value);
        self
    }

    pub fn entity_type(mut self, value: String) -> Self {
        self.entity_type = Some(value);
        self
    }

    pub fn entity_types(mut self, value: Vec<String>) -> Self {
        self.entity_types = Some(value);
        self
    }

    pub fn identity_attributes(
        mut self,
        value: crate::datadogV2::model::SecurityEntityIdentityAttributes,
    ) -> Self {
        self.identity_attributes = Some(value);
        self
    }

    pub fn resolved_entity_id(mut self, value: String) -> Self {
        self.resolved_entity_id = Some(value);
        self
    }

    pub fn resolved_entity_name(mut self, value: String) -> Self {
        self.resolved_entity_name = Some(value);
        self
    }

    pub fn resource_i_ds(mut self, value: Vec<String>) -> Self {
        self.resource_i_ds = Some(value);
        self
    }

    pub fn top_contributor_names(mut self, value: Vec<String>) -> Self {
        self.top_contributor_names = Some(value);
        self
    }

    pub fn top_contributor_scores(mut self, value: Vec<f64>) -> Self {
        self.top_contributor_scores = Some(value);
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

impl<'de> Deserialize<'de> for SecurityEntityRiskScoreAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityEntityRiskScoreAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityEntityRiskScoreAttributesVisitor {
            type Value = SecurityEntityRiskScoreAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut account_ids: Option<Vec<String>> = None;
                let mut base_risk_score: Option<f64> = None;
                let mut child_entity_count: Option<i64> = None;
                let mut config_risks: Option<crate::datadogV2::model::SecurityEntityConfigRisks> =
                    None;
                let mut entity_metadata: Option<crate::datadogV2::model::SecurityEntityMetadata> =
                    None;
                let mut entity_name: Option<String> = None;
                let mut entity_providers: Option<Vec<String>> = None;
                let mut entity_roles: Option<Vec<String>> = None;
                let mut entity_sub_types: Option<Vec<String>> = None;
                let mut entity_type: Option<String> = None;
                let mut entity_types: Option<Vec<String>> = None;
                let mut first_detected: Option<i64> = None;
                let mut identity_attributes: Option<
                    crate::datadogV2::model::SecurityEntityIdentityAttributes,
                > = None;
                let mut last_activity_title: Option<String> = None;
                let mut last_detected: Option<i64> = None;
                let mut resolved_entity_id: Option<String> = None;
                let mut resolved_entity_name: Option<String> = None;
                let mut resource_i_ds: Option<Vec<String>> = None;
                let mut risk_score: Option<f64> = None;
                let mut risk_score_evolution: Option<f64> = None;
                let mut severity: Option<
                    crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity,
                > = None;
                let mut signals_detected: Option<i64> = None;
                let mut top_contributor_names: Option<Vec<String>> = None;
                let mut top_contributor_scores: Option<Vec<f64>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "accountIds" => {
                            account_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "baseRiskScore" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            base_risk_score =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "childEntityCount" => {
                            if v.is_null() {
                                continue;
                            }
                            child_entity_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "configRisks" => {
                            config_risks =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entityMetadata" => {
                            entity_metadata =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entityName" => {
                            if v.is_null() {
                                continue;
                            }
                            entity_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entityProviders" => {
                            entity_providers =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entityRoles" => {
                            if v.is_null() {
                                continue;
                            }
                            entity_roles =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entitySubTypes" => {
                            entity_sub_types =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entityType" => {
                            if v.is_null() {
                                continue;
                            }
                            entity_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entityTypes" => {
                            if v.is_null() {
                                continue;
                            }
                            entity_types =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "firstDetected" => {
                            first_detected =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "identityAttributes" => {
                            if v.is_null() {
                                continue;
                            }
                            identity_attributes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lastActivityTitle" => {
                            last_activity_title =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lastDetected" => {
                            last_detected =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resolvedEntityID" => {
                            if v.is_null() {
                                continue;
                            }
                            resolved_entity_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resolvedEntityName" => {
                            if v.is_null() {
                                continue;
                            }
                            resolved_entity_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resourceIDs" => {
                            if v.is_null() {
                                continue;
                            }
                            resource_i_ds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "riskScore" => {
                            risk_score = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "riskScoreEvolution" => {
                            risk_score_evolution =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "severity" => {
                            severity = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _severity) = severity {
                                match _severity {
                                    crate::datadogV2::model::SecurityEntityRiskScoreAttributesSeverity::UnparsedObject(_severity) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "signalsDetected" => {
                            signals_detected =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "topContributorNames" => {
                            if v.is_null() {
                                continue;
                            }
                            top_contributor_names =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "topContributorScores" => {
                            if v.is_null() {
                                continue;
                            }
                            top_contributor_scores =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let account_ids =
                    account_ids.ok_or_else(|| M::Error::missing_field("account_ids"))?;
                let config_risks =
                    config_risks.ok_or_else(|| M::Error::missing_field("config_risks"))?;
                let entity_metadata =
                    entity_metadata.ok_or_else(|| M::Error::missing_field("entity_metadata"))?;
                let entity_providers =
                    entity_providers.ok_or_else(|| M::Error::missing_field("entity_providers"))?;
                let entity_sub_types =
                    entity_sub_types.ok_or_else(|| M::Error::missing_field("entity_sub_types"))?;
                let first_detected =
                    first_detected.ok_or_else(|| M::Error::missing_field("first_detected"))?;
                let last_activity_title = last_activity_title
                    .ok_or_else(|| M::Error::missing_field("last_activity_title"))?;
                let last_detected =
                    last_detected.ok_or_else(|| M::Error::missing_field("last_detected"))?;
                let risk_score = risk_score.ok_or_else(|| M::Error::missing_field("risk_score"))?;
                let risk_score_evolution = risk_score_evolution
                    .ok_or_else(|| M::Error::missing_field("risk_score_evolution"))?;
                let severity = severity.ok_or_else(|| M::Error::missing_field("severity"))?;
                let signals_detected =
                    signals_detected.ok_or_else(|| M::Error::missing_field("signals_detected"))?;

                let content = SecurityEntityRiskScoreAttributes {
                    account_ids,
                    base_risk_score,
                    child_entity_count,
                    config_risks,
                    entity_metadata,
                    entity_name,
                    entity_providers,
                    entity_roles,
                    entity_sub_types,
                    entity_type,
                    entity_types,
                    first_detected,
                    identity_attributes,
                    last_activity_title,
                    last_detected,
                    resolved_entity_id,
                    resolved_entity_name,
                    resource_i_ds,
                    risk_score,
                    risk_score_evolution,
                    severity,
                    signals_detected,
                    top_contributor_names,
                    top_contributor_scores,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityEntityRiskScoreAttributesVisitor)
    }
}
