// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Routing rule configuration and metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayRoutingRuleAttributes {
    /// Time when the resource was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Description of the routing rule. Absent when unset.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Human-readable name of the routing rule. Absent when unset; show the slug instead.
    #[serde(rename = "display_name")]
    pub display_name: Option<String>,
    /// Provider statuses on which a request moves on to the rule's next target, as it does for 429 and 5xx.
    /// Empty keeps the default behavior, where these statuses are returned to the caller. Older versions of the
    /// API omit it, which also means none.
    #[serde(rename = "fallback_status_codes")]
    pub fallback_status_codes:
        Option<Vec<crate::datadogV2::model::AiGatewayRoutingRuleFallbackStatusCode>>,
    /// A route paused with `decision_provider_removed` needs a replacement decision provider. A route paused with `unsupported_ordering` needs a supported routing order. Saving a valid routing configuration resumes the route.
    #[serde(rename = "repair_reason")]
    pub repair_reason: Option<crate::datadogV2::model::AiGatewayRoutingRepairReason>,
    /// Stable numeric route identifier used by scoped policies and `ai-gateway-route` restriction policies.
    #[serde(rename = "route_id")]
    pub route_id: i64,
    #[serde(rename = "tiers")]
    pub tiers: Vec<crate::datadogV2::model::AiGatewayRoutingRuleTier>,
    /// Time when the resource was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayRoutingRuleAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        route_id: i64,
        tiers: Vec<crate::datadogV2::model::AiGatewayRoutingRuleTier>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> AiGatewayRoutingRuleAttributes {
        AiGatewayRoutingRuleAttributes {
            created_at,
            description: None,
            display_name: None,
            fallback_status_codes: None,
            repair_reason: None,
            route_id,
            tiers,
            updated_at,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }

    pub fn fallback_status_codes(
        mut self,
        value: Vec<crate::datadogV2::model::AiGatewayRoutingRuleFallbackStatusCode>,
    ) -> Self {
        self.fallback_status_codes = Some(value);
        self
    }

    pub fn repair_reason(
        mut self,
        value: crate::datadogV2::model::AiGatewayRoutingRepairReason,
    ) -> Self {
        self.repair_reason = Some(value);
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

impl<'de> Deserialize<'de> for AiGatewayRoutingRuleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayRoutingRuleAttributesVisitor;
        impl<'a> Visitor<'a> for AiGatewayRoutingRuleAttributesVisitor {
            type Value = AiGatewayRoutingRuleAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut description: Option<String> = None;
                let mut display_name: Option<String> = None;
                let mut fallback_status_codes: Option<
                    Vec<crate::datadogV2::model::AiGatewayRoutingRuleFallbackStatusCode>,
                > = None;
                let mut repair_reason: Option<
                    crate::datadogV2::model::AiGatewayRoutingRepairReason,
                > = None;
                let mut route_id: Option<i64> = None;
                let mut tiers: Option<Vec<crate::datadogV2::model::AiGatewayRoutingRuleTier>> =
                    None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "display_name" => {
                            if v.is_null() {
                                continue;
                            }
                            display_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "fallback_status_codes" => {
                            if v.is_null() {
                                continue;
                            }
                            fallback_status_codes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "repair_reason" => {
                            if v.is_null() {
                                continue;
                            }
                            repair_reason =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _repair_reason) = repair_reason {
                                match _repair_reason {
                                    crate::datadogV2::model::AiGatewayRoutingRepairReason::UnparsedObject(_repair_reason) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "route_id" => {
                            route_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tiers" => {
                            tiers = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let route_id = route_id.ok_or_else(|| M::Error::missing_field("route_id"))?;
                let tiers = tiers.ok_or_else(|| M::Error::missing_field("tiers"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;

                let content = AiGatewayRoutingRuleAttributes {
                    created_at,
                    description,
                    display_name,
                    fallback_status_codes,
                    repair_reason,
                    route_id,
                    tiers,
                    updated_at,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayRoutingRuleAttributesVisitor)
    }
}
