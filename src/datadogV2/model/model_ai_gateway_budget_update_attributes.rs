// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Mutable attributes of an AI Gateway budget. Only the attributes sent are changed.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayBudgetUpdateAttributes {
    /// Whether a capacity change also applies to the active accounting period. Requires capacity_microcents. Unsupported for template budgets.
    #[serde(rename = "apply_to_current_period")]
    pub apply_to_current_period: Option<bool>,
    /// Default capacity for future accounting periods, in microcents.
    #[serde(rename = "capacity_microcents")]
    pub capacity_microcents: Option<i64>,
    /// Whether the budget is enabled.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// Action taken when spend exceeds the budget.
    #[serde(rename = "enforcement")]
    pub enforcement: Option<crate::datadogV2::model::AiGatewayBudgetEnforcement>,
    /// The `scope_updated_at` value the client last read, in RFC 3339 format, or an empty string if the scope has
    /// never changed. Omit to skip the check. The comparison uses millisecond precision, so a value that
    /// round-trips through a date type with millisecond precision still matches. When the update sends a scope
    /// attribute or sets `track_existing` to `true`, and the saved scope has changed since, the update returns 409.
    /// The check detects only scope changes whose timestamps differ at millisecond precision.
    #[serde(rename = "expected_scope_updated_at")]
    pub expected_scope_updated_at: Option<String>,
    /// Replaces the tags added to the budget's Datadog monitor and updates the monitor. An empty array removes them. Null or omitted keeps them. The rules on create apply. Returns 400 when Monitor Gateway rejects the monitor with the new tags.
    #[serde(
        rename = "monitor_tags",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub monitor_tags: Option<Option<Vec<String>>>,
    /// Human-readable resource name.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Optional reason recorded with an active-period capacity adjustment.
    #[serde(rename = "reason")]
    pub reason: Option<String>,
    /// Replaces the selector of a template budget. Applies only to budgets with a selector. Send the same
    /// dimensions with the same `per_value` flags as the saved selector; only the `values` of each entry can
    /// change. An entry with `per_value` set to `true` can switch between a list and any value (`values`
    /// omitted), and its list must keep at least two values. An entry with `per_value` set to `false` that lists
    /// values must keep a list. Omit to keep the current selector.
    #[serde(rename = "selector")]
    pub selector: Option<Vec<crate::datadogV2::model::AiGatewayBudgetSelectorEntry>>,
    /// Replaces all scope tags of a budget without a selector. An empty object clears them. Omit to keep the
    /// current tags. Keys must be nonempty and at most 256 characters, and reserved metadata keys are rejected.
    #[serde(rename = "tags")]
    pub tags: Option<std::collections::BTreeMap<String, String>>,
    /// Replaces the Datadog Team scope with a Team UUID. An empty string clears it. Omit to keep the current
    /// Team scope. Applies only to budgets without a selector.
    #[serde(rename = "team_id")]
    pub team_id: Option<String>,
    /// Recount current-period spend from historical priced LLM Observability spans. Each counter is adjusted by
    /// the difference between the spend that matches the budget's current scope this period and the spend already
    /// charged to the budget, and never goes below zero. Charges recorded after the recount starts are kept. After
    /// a scope change, the recount adds earlier spend that now matches and removes spend that no longer matches,
    /// down to zero when the new scope has none. For a template budget, each counter is recounted. Defaults to
    /// false. When false, spend already counted in the current period is kept. The response's
    /// `track_existing_status` reports whether the recount succeeded. To retry a failed recount, including one that
    /// followed a scope change, send an update with `track_existing` set to `true` and the `scope_updated_at` from
    /// the failed recount's response as `expected_scope_updated_at`, so the retry recounts the same scope. A 409
    /// means the scope changed since; read the budget again before retrying.
    #[serde(rename = "track_existing")]
    pub track_existing: Option<bool>,
    /// Replaces the user scope with a user UUID. An empty string clears it. Omit to keep the current user scope.
    /// Applies only to budgets without a selector.
    #[serde(rename = "user_id")]
    pub user_id: Option<String>,
    /// Fraction of capacity at which to issue a warning.
    #[serde(rename = "warning_threshold")]
    pub warning_threshold: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayBudgetUpdateAttributes {
    pub fn new() -> AiGatewayBudgetUpdateAttributes {
        AiGatewayBudgetUpdateAttributes {
            apply_to_current_period: None,
            capacity_microcents: None,
            enabled: None,
            enforcement: None,
            expected_scope_updated_at: None,
            monitor_tags: None,
            name: None,
            reason: None,
            selector: None,
            tags: None,
            team_id: None,
            track_existing: None,
            user_id: None,
            warning_threshold: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn apply_to_current_period(mut self, value: bool) -> Self {
        self.apply_to_current_period = Some(value);
        self
    }

    pub fn capacity_microcents(mut self, value: i64) -> Self {
        self.capacity_microcents = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn enforcement(
        mut self,
        value: crate::datadogV2::model::AiGatewayBudgetEnforcement,
    ) -> Self {
        self.enforcement = Some(value);
        self
    }

    pub fn expected_scope_updated_at(mut self, value: String) -> Self {
        self.expected_scope_updated_at = Some(value);
        self
    }

    pub fn monitor_tags(mut self, value: Option<Vec<String>>) -> Self {
        self.monitor_tags = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn reason(mut self, value: String) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn selector(
        mut self,
        value: Vec<crate::datadogV2::model::AiGatewayBudgetSelectorEntry>,
    ) -> Self {
        self.selector = Some(value);
        self
    }

    pub fn tags(mut self, value: std::collections::BTreeMap<String, String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn team_id(mut self, value: String) -> Self {
        self.team_id = Some(value);
        self
    }

    pub fn track_existing(mut self, value: bool) -> Self {
        self.track_existing = Some(value);
        self
    }

    pub fn user_id(mut self, value: String) -> Self {
        self.user_id = Some(value);
        self
    }

    pub fn warning_threshold(mut self, value: f64) -> Self {
        self.warning_threshold = Some(value);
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

impl Default for AiGatewayBudgetUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for AiGatewayBudgetUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayBudgetUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for AiGatewayBudgetUpdateAttributesVisitor {
            type Value = AiGatewayBudgetUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut apply_to_current_period: Option<bool> = None;
                let mut capacity_microcents: Option<i64> = None;
                let mut enabled: Option<bool> = None;
                let mut enforcement: Option<crate::datadogV2::model::AiGatewayBudgetEnforcement> =
                    None;
                let mut expected_scope_updated_at: Option<String> = None;
                let mut monitor_tags: Option<Option<Vec<String>>> = None;
                let mut name: Option<String> = None;
                let mut reason: Option<String> = None;
                let mut selector: Option<
                    Vec<crate::datadogV2::model::AiGatewayBudgetSelectorEntry>,
                > = None;
                let mut tags: Option<std::collections::BTreeMap<String, String>> = None;
                let mut team_id: Option<String> = None;
                let mut track_existing: Option<bool> = None;
                let mut user_id: Option<String> = None;
                let mut warning_threshold: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "apply_to_current_period" => {
                            if v.is_null() {
                                continue;
                            }
                            apply_to_current_period =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "capacity_microcents" => {
                            if v.is_null() {
                                continue;
                            }
                            capacity_microcents =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enforcement" => {
                            if v.is_null() {
                                continue;
                            }
                            enforcement =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _enforcement) = enforcement {
                                match _enforcement {
                                    crate::datadogV2::model::AiGatewayBudgetEnforcement::UnparsedObject(_enforcement) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "expected_scope_updated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            expected_scope_updated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "monitor_tags" => {
                            monitor_tags =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reason" => {
                            if v.is_null() {
                                continue;
                            }
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "selector" => {
                            if v.is_null() {
                                continue;
                            }
                            selector = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "team_id" => {
                            if v.is_null() {
                                continue;
                            }
                            team_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "track_existing" => {
                            if v.is_null() {
                                continue;
                            }
                            track_existing =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "user_id" => {
                            if v.is_null() {
                                continue;
                            }
                            user_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "warning_threshold" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            warning_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = AiGatewayBudgetUpdateAttributes {
                    apply_to_current_period,
                    capacity_microcents,
                    enabled,
                    enforcement,
                    expected_scope_updated_at,
                    monitor_tags,
                    name,
                    reason,
                    selector,
                    tags,
                    team_id,
                    track_existing,
                    user_id,
                    warning_threshold,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayBudgetUpdateAttributesVisitor)
    }
}
