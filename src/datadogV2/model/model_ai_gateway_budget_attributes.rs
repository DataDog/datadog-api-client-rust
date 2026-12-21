// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// AI Gateway budget configuration and metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayBudgetAttributes {
    /// Budget capacity in microcents.
    #[serde(rename = "capacity_microcents")]
    pub capacity_microcents: i64,
    /// Time when the resource was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Identifier of the principal that created the resource.
    #[serde(rename = "created_by")]
    pub created_by: String,
    /// Whether the resource is enabled.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// Action taken when spend exceeds the budget.
    #[serde(rename = "enforcement")]
    pub enforcement: crate::datadogV2::model::AiGatewayBudgetEnforcement,
    /// Datadog monitor ID provisioned for this budget. Null when monitor provisioning was skipped or failed.
    #[serialize_always]
    #[serde(rename = "monitor_id")]
    pub monitor_id: Option<i64>,
    /// Result of the last attempt to sync the Datadog monitor with this rule. `rejected` means Datadog refused the change, for example because of the organization's monitor tag policy, so the monitor doesn't reflect the latest saved rule. Saving the rule again retries the sync. Absent until the first attempt is recorded.
    #[serde(rename = "monitor_status")]
    pub monitor_status: Option<crate::datadogV2::model::AiGatewayMonitorStatus>,
    /// When the last attempt to sync the Datadog monitor finished. Absent until the first attempt is recorded.
    #[serde(rename = "monitor_status_checked_at")]
    pub monitor_status_checked_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Why Datadog rejected the monitor change. Set only when `monitor_status` is `rejected`.
    #[serde(rename = "monitor_status_reason")]
    pub monitor_status_reason: Option<String>,
    /// Tags added to the budget's Datadog monitor. Empty when there are none.
    #[serde(rename = "monitor_tags")]
    pub monitor_tags: Option<Vec<String>>,
    /// Human-readable resource name.
    #[serde(rename = "name")]
    pub name: String,
    /// Whether provider or model scope metadata was withheld. Omit unchanged scope fields on an unrelated update to preserve their saved values.
    #[serde(rename = "scope_restricted")]
    pub scope_restricted: bool,
    /// Time when the budget's scope (its user, Team, tags, or selector values) last changed. Null if the scope
    /// has not changed since the budget was created. Send it back as `expected_scope_updated_at`, or send an empty
    /// string when it is null; the comparison uses millisecond precision, so a value that round-trips through a
    /// date type with millisecond precision still matches.
    #[serde(
        rename = "scope_updated_at",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub scope_updated_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// Dimension rules for a template budget. A nonempty selector creates independent counters for matched instances. Omit or pass an empty selector for a legacy fixed-scope budget.
    #[serde(
        rename = "selector",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub selector: Option<Option<Vec<crate::datadogV2::model::AiGatewayBudgetSelectorEntry>>>,
    /// Request tags that must match for the budget to apply.
    #[serde(rename = "tags")]
    pub tags: std::collections::BTreeMap<String, String>,
    /// Optional Datadog Team scope.
    #[serde(rename = "team_id")]
    pub team_id: Option<uuid::Uuid>,
    /// Result of the `track_existing` recount. Present on update responses only when the request sets
    /// `track_existing` to `true`. A failed recount leaves the other changes, including a scope change, saved.
    /// Retry it with another update.
    #[serde(rename = "track_existing_status")]
    pub track_existing_status: Option<crate::datadogV2::model::AiGatewayBudgetTrackExistingStatus>,
    /// Time when the resource was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// User scope. Omitted when the budget is not user-scoped.
    #[serde(rename = "user_id")]
    pub user_id: Option<uuid::Uuid>,
    /// Fraction of capacity at which to issue a warning.
    #[serde(rename = "warning_threshold")]
    pub warning_threshold: f64,
    /// UTC accounting period for a budget.
    #[serde(rename = "window_policy")]
    pub window_policy: crate::datadogV2::model::AiGatewayBudgetWindowPolicy,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayBudgetAttributes {
    pub fn new(
        capacity_microcents: i64,
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: String,
        enabled: bool,
        enforcement: crate::datadogV2::model::AiGatewayBudgetEnforcement,
        monitor_id: Option<i64>,
        name: String,
        scope_restricted: bool,
        tags: std::collections::BTreeMap<String, String>,
        updated_at: chrono::DateTime<chrono::Utc>,
        warning_threshold: f64,
        window_policy: crate::datadogV2::model::AiGatewayBudgetWindowPolicy,
    ) -> AiGatewayBudgetAttributes {
        AiGatewayBudgetAttributes {
            capacity_microcents,
            created_at,
            created_by,
            enabled,
            enforcement,
            monitor_id,
            monitor_status: None,
            monitor_status_checked_at: None,
            monitor_status_reason: None,
            monitor_tags: None,
            name,
            scope_restricted,
            scope_updated_at: None,
            selector: None,
            tags,
            team_id: None,
            track_existing_status: None,
            updated_at,
            user_id: None,
            warning_threshold,
            window_policy,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn monitor_status(
        mut self,
        value: crate::datadogV2::model::AiGatewayMonitorStatus,
    ) -> Self {
        self.monitor_status = Some(value);
        self
    }

    pub fn monitor_status_checked_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.monitor_status_checked_at = Some(value);
        self
    }

    pub fn monitor_status_reason(mut self, value: String) -> Self {
        self.monitor_status_reason = Some(value);
        self
    }

    pub fn monitor_tags(mut self, value: Vec<String>) -> Self {
        self.monitor_tags = Some(value);
        self
    }

    pub fn scope_updated_at(mut self, value: Option<chrono::DateTime<chrono::Utc>>) -> Self {
        self.scope_updated_at = Some(value);
        self
    }

    pub fn selector(
        mut self,
        value: Option<Vec<crate::datadogV2::model::AiGatewayBudgetSelectorEntry>>,
    ) -> Self {
        self.selector = Some(value);
        self
    }

    pub fn team_id(mut self, value: uuid::Uuid) -> Self {
        self.team_id = Some(value);
        self
    }

    pub fn track_existing_status(
        mut self,
        value: crate::datadogV2::model::AiGatewayBudgetTrackExistingStatus,
    ) -> Self {
        self.track_existing_status = Some(value);
        self
    }

    pub fn user_id(mut self, value: uuid::Uuid) -> Self {
        self.user_id = Some(value);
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

impl<'de> Deserialize<'de> for AiGatewayBudgetAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayBudgetAttributesVisitor;
        impl<'a> Visitor<'a> for AiGatewayBudgetAttributesVisitor {
            type Value = AiGatewayBudgetAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut capacity_microcents: Option<i64> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<String> = None;
                let mut enabled: Option<bool> = None;
                let mut enforcement: Option<crate::datadogV2::model::AiGatewayBudgetEnforcement> =
                    None;
                let mut monitor_id: Option<Option<i64>> = None;
                let mut monitor_status: Option<crate::datadogV2::model::AiGatewayMonitorStatus> =
                    None;
                let mut monitor_status_checked_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut monitor_status_reason: Option<String> = None;
                let mut monitor_tags: Option<Vec<String>> = None;
                let mut name: Option<String> = None;
                let mut scope_restricted: Option<bool> = None;
                let mut scope_updated_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut selector: Option<
                    Option<Vec<crate::datadogV2::model::AiGatewayBudgetSelectorEntry>>,
                > = None;
                let mut tags: Option<std::collections::BTreeMap<String, String>> = None;
                let mut team_id: Option<uuid::Uuid> = None;
                let mut track_existing_status: Option<
                    crate::datadogV2::model::AiGatewayBudgetTrackExistingStatus,
                > = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut user_id: Option<uuid::Uuid> = None;
                let mut warning_threshold: Option<f64> = None;
                let mut window_policy: Option<
                    crate::datadogV2::model::AiGatewayBudgetWindowPolicy,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "capacity_microcents" => {
                            capacity_microcents =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enforcement" => {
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
                        "monitor_id" => {
                            monitor_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "monitor_status" => {
                            if v.is_null() {
                                continue;
                            }
                            monitor_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _monitor_status) = monitor_status {
                                match _monitor_status {
                                    crate::datadogV2::model::AiGatewayMonitorStatus::UnparsedObject(_monitor_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "monitor_status_checked_at" => {
                            if v.is_null() {
                                continue;
                            }
                            monitor_status_checked_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "monitor_status_reason" => {
                            if v.is_null() {
                                continue;
                            }
                            monitor_status_reason =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "monitor_tags" => {
                            if v.is_null() {
                                continue;
                            }
                            monitor_tags =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope_restricted" => {
                            scope_restricted =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope_updated_at" => {
                            scope_updated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "selector" => {
                            selector = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "team_id" => {
                            if v.is_null() {
                                continue;
                            }
                            team_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "track_existing_status" => {
                            if v.is_null() {
                                continue;
                            }
                            track_existing_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _track_existing_status) = track_existing_status {
                                match _track_existing_status {
                                    crate::datadogV2::model::AiGatewayBudgetTrackExistingStatus::UnparsedObject(_track_existing_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "user_id" => {
                            if v.is_null() {
                                continue;
                            }
                            user_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "warning_threshold" => {
                            warning_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "window_policy" => {
                            window_policy =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _window_policy) = window_policy {
                                match _window_policy {
                                    crate::datadogV2::model::AiGatewayBudgetWindowPolicy::UnparsedObject(_window_policy) => {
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
                let capacity_microcents = capacity_microcents
                    .ok_or_else(|| M::Error::missing_field("capacity_microcents"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_by = created_by.ok_or_else(|| M::Error::missing_field("created_by"))?;
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let enforcement =
                    enforcement.ok_or_else(|| M::Error::missing_field("enforcement"))?;
                let monitor_id = monitor_id.ok_or_else(|| M::Error::missing_field("monitor_id"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let scope_restricted =
                    scope_restricted.ok_or_else(|| M::Error::missing_field("scope_restricted"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;
                let warning_threshold = warning_threshold
                    .ok_or_else(|| M::Error::missing_field("warning_threshold"))?;
                let window_policy =
                    window_policy.ok_or_else(|| M::Error::missing_field("window_policy"))?;

                let content = AiGatewayBudgetAttributes {
                    capacity_microcents,
                    created_at,
                    created_by,
                    enabled,
                    enforcement,
                    monitor_id,
                    monitor_status,
                    monitor_status_checked_at,
                    monitor_status_reason,
                    monitor_tags,
                    name,
                    scope_restricted,
                    scope_updated_at,
                    selector,
                    tags,
                    team_id,
                    track_existing_status,
                    updated_at,
                    user_id,
                    warning_threshold,
                    window_policy,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayBudgetAttributesVisitor)
    }
}
