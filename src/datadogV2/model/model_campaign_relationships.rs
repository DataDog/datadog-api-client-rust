// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Resources related to a campaign.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CampaignRelationships {
    /// The score of the campaign, returned with `include=scores`. The resource is in `included`.
    #[serde(rename = "campaign_score")]
    pub campaign_score: Option<crate::datadogV2::model::CampaignRelationshipScore>,
    /// The policy scope of the campaign, set when the campaign has a scope. The resource is in `included`.
    #[serde(rename = "policy_scope")]
    pub policy_scope: Option<crate::datadogV2::model::CampaignRelationshipPolicyScope>,
    /// The score of each rule of the campaign that has one, returned with `include=scores`. The resources are in `included`.
    #[serde(rename = "rule_scores")]
    pub rule_scores: Option<crate::datadogV2::model::CampaignRelationshipScores>,
    /// The rules of the campaign.
    #[serde(rename = "rules")]
    pub rules: Option<crate::datadogV2::model::CampaignRelationshipRules>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CampaignRelationships {
    pub fn new() -> CampaignRelationships {
        CampaignRelationships {
            campaign_score: None,
            policy_scope: None,
            rule_scores: None,
            rules: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn campaign_score(
        mut self,
        value: crate::datadogV2::model::CampaignRelationshipScore,
    ) -> Self {
        self.campaign_score = Some(value);
        self
    }

    pub fn policy_scope(
        mut self,
        value: crate::datadogV2::model::CampaignRelationshipPolicyScope,
    ) -> Self {
        self.policy_scope = Some(value);
        self
    }

    pub fn rule_scores(
        mut self,
        value: crate::datadogV2::model::CampaignRelationshipScores,
    ) -> Self {
        self.rule_scores = Some(value);
        self
    }

    pub fn rules(mut self, value: crate::datadogV2::model::CampaignRelationshipRules) -> Self {
        self.rules = Some(value);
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

impl Default for CampaignRelationships {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for CampaignRelationships {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CampaignRelationshipsVisitor;
        impl<'a> Visitor<'a> for CampaignRelationshipsVisitor {
            type Value = CampaignRelationships;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut campaign_score: Option<crate::datadogV2::model::CampaignRelationshipScore> =
                    None;
                let mut policy_scope: Option<
                    crate::datadogV2::model::CampaignRelationshipPolicyScope,
                > = None;
                let mut rule_scores: Option<crate::datadogV2::model::CampaignRelationshipScores> =
                    None;
                let mut rules: Option<crate::datadogV2::model::CampaignRelationshipRules> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "campaign_score" => {
                            if v.is_null() {
                                continue;
                            }
                            campaign_score =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "policy_scope" => {
                            if v.is_null() {
                                continue;
                            }
                            policy_scope =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_scores" => {
                            if v.is_null() {
                                continue;
                            }
                            rule_scores =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rules" => {
                            if v.is_null() {
                                continue;
                            }
                            rules = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = CampaignRelationships {
                    campaign_score,
                    policy_scope,
                    rule_scores,
                    rules,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CampaignRelationshipsVisitor)
    }
}
