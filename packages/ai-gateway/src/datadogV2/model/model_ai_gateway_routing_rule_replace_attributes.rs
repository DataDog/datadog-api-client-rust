// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Partial route update. Omit tiers to preserve the entire graph, including hidden selections. Saved target IDs retain omitted settings. Replacing tiers must explicitly retain or remove every hidden occurrence.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayRoutingRuleReplaceAttributes {
    /// Optional description of what the routing rule is for. Up to 500 characters.
    /// Omit it or send null to keep the saved description. Send an empty string to clear it.
    #[serde(
        rename = "description",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub description: Option<Option<String>>,
    /// Optional human-readable name shown in place of the slug. Up to 100 characters on one line.
    /// Omit it or send null to keep the saved display name. Send an empty string to clear it.
    #[serde(
        rename = "display_name",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub display_name: Option<Option<String>>,
    /// Saved route revision. A mismatched value returns 409 without changes.
    #[serde(rename = "expected_updated_at")]
    pub expected_updated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Provider statuses on which a request moves on to the rule's next target, as it does for 429 and 5xx.
    /// Omit it or send null to keep the saved list. Send an empty array to restore the default behavior.
    #[serde(
        rename = "fallback_status_codes",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub fallback_status_codes:
        Option<Option<Vec<crate::datadogV2::model::AiGatewayRoutingRuleFallbackStatusCode>>>,
    /// Parent-local saved occurrence IDs explicitly removed from the submitted tiers. IDs must be distinct, belong to this route, and not also be retained.
    #[serde(rename = "removed_target_ids")]
    pub removed_target_ids: Option<Vec<i64>>,
    #[serde(rename = "tiers")]
    pub tiers: Option<Vec<crate::datadogV2::model::AiGatewayRoutingRuleTierRequest>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayRoutingRuleReplaceAttributes {
    pub fn new() -> AiGatewayRoutingRuleReplaceAttributes {
        AiGatewayRoutingRuleReplaceAttributes {
            description: None,
            display_name: None,
            expected_updated_at: None,
            fallback_status_codes: None,
            removed_target_ids: None,
            tiers: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
        self
    }

    pub fn display_name(mut self, value: Option<String>) -> Self {
        self.display_name = Some(value);
        self
    }

    pub fn expected_updated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.expected_updated_at = Some(value);
        self
    }

    pub fn fallback_status_codes(
        mut self,
        value: Option<Vec<crate::datadogV2::model::AiGatewayRoutingRuleFallbackStatusCode>>,
    ) -> Self {
        self.fallback_status_codes = Some(value);
        self
    }

    pub fn removed_target_ids(mut self, value: Vec<i64>) -> Self {
        self.removed_target_ids = Some(value);
        self
    }

    pub fn tiers(
        mut self,
        value: Vec<crate::datadogV2::model::AiGatewayRoutingRuleTierRequest>,
    ) -> Self {
        self.tiers = Some(value);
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

impl Default for AiGatewayRoutingRuleReplaceAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for AiGatewayRoutingRuleReplaceAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayRoutingRuleReplaceAttributesVisitor;
        impl<'a> Visitor<'a> for AiGatewayRoutingRuleReplaceAttributesVisitor {
            type Value = AiGatewayRoutingRuleReplaceAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut description: Option<Option<String>> = None;
                let mut display_name: Option<Option<String>> = None;
                let mut expected_updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut fallback_status_codes: Option<
                    Option<Vec<crate::datadogV2::model::AiGatewayRoutingRuleFallbackStatusCode>>,
                > = None;
                let mut removed_target_ids: Option<Vec<i64>> = None;
                let mut tiers: Option<
                    Vec<crate::datadogV2::model::AiGatewayRoutingRuleTierRequest>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "display_name" => {
                            display_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expected_updated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            expected_updated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "fallback_status_codes" => {
                            fallback_status_codes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "removed_target_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            removed_target_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tiers" => {
                            if v.is_null() {
                                continue;
                            }
                            tiers = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = AiGatewayRoutingRuleReplaceAttributes {
                    description,
                    display_name,
                    expected_updated_at,
                    fallback_status_codes,
                    removed_target_ids,
                    tiers,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayRoutingRuleReplaceAttributesVisitor)
    }
}
