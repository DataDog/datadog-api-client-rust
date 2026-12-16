// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of a telemetry quota.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TelemetryQuotaAttributes {
    /// The time the quota was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// The UUID of the user who created the quota.
    #[serde(rename = "created_by")]
    pub created_by: Option<uuid::Uuid>,
    /// The percentage of the limit above which all events are dropped. Omitted when dropping is
    /// turned off.
    #[serde(rename = "dropping_threshold")]
    pub dropping_threshold: Option<i32>,
    /// Whether the quota is enforced.
    #[serde(rename = "enabled")]
    pub enabled: bool,
    /// The length of the quota window: `daily` or `monthly`. Set when the quota is created; it
    /// can't be changed.
    #[serde(rename = "granularity")]
    pub granularity: crate::datadogV2::model::TelemetryQuotaGranularity,
    /// The maximum number of events allowed in each quota window.
    #[serde(rename = "limit")]
    pub limit: i64,
    /// The name of the quota.
    #[serde(rename = "name")]
    pub name: String,
    /// The notification thresholds of the quota. At most 10.
    #[serde(rename = "notification_thresholds")]
    pub notification_thresholds: Vec<crate::datadogV2::model::TelemetryQuotaNotificationThreshold>,
    /// The telemetry source the quota applies to. Set when the quota is created; it can't be changed.
    #[serde(rename = "origin")]
    pub origin: crate::datadogV2::model::TelemetryQuotaOrigin,
    /// The percentage of events kept while the quota is sampling. Omitted when sampling is
    /// turned off.
    #[serde(rename = "sampling_rate")]
    pub sampling_rate: Option<i32>,
    /// The percentage of the limit above which events are sampled. Omitted when sampling is
    /// turned off.
    #[serde(rename = "sampling_threshold")]
    pub sampling_threshold: Option<i32>,
    /// The current enforcement status of the quota.
    /// - `ok`: no notification threshold has been crossed.
    /// - `notified`: a notification threshold has been crossed, but events aren't being limited.
    /// - `quota_met`: usage has reached the limit, but no sampling or dropping applies yet.
    /// - `sampling`: the quota is sampling events.
    /// - `dropping`: the quota is dropping events.
    /// - `disabled`: the quota isn't enabled.
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::TelemetryQuotaStatus>,
    /// The time the quota was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TelemetryQuotaAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        enabled: bool,
        granularity: crate::datadogV2::model::TelemetryQuotaGranularity,
        limit: i64,
        name: String,
        notification_thresholds: Vec<crate::datadogV2::model::TelemetryQuotaNotificationThreshold>,
        origin: crate::datadogV2::model::TelemetryQuotaOrigin,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> TelemetryQuotaAttributes {
        TelemetryQuotaAttributes {
            created_at,
            created_by: None,
            dropping_threshold: None,
            enabled,
            granularity,
            limit,
            name,
            notification_thresholds,
            origin,
            sampling_rate: None,
            sampling_threshold: None,
            status: None,
            updated_at,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn created_by(mut self, value: uuid::Uuid) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn dropping_threshold(mut self, value: i32) -> Self {
        self.dropping_threshold = Some(value);
        self
    }

    pub fn sampling_rate(mut self, value: i32) -> Self {
        self.sampling_rate = Some(value);
        self
    }

    pub fn sampling_threshold(mut self, value: i32) -> Self {
        self.sampling_threshold = Some(value);
        self
    }

    pub fn status(mut self, value: crate::datadogV2::model::TelemetryQuotaStatus) -> Self {
        self.status = Some(value);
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

impl<'de> Deserialize<'de> for TelemetryQuotaAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TelemetryQuotaAttributesVisitor;
        impl<'a> Visitor<'a> for TelemetryQuotaAttributesVisitor {
            type Value = TelemetryQuotaAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<uuid::Uuid> = None;
                let mut dropping_threshold: Option<i32> = None;
                let mut enabled: Option<bool> = None;
                let mut granularity: Option<crate::datadogV2::model::TelemetryQuotaGranularity> =
                    None;
                let mut limit: Option<i64> = None;
                let mut name: Option<String> = None;
                let mut notification_thresholds: Option<
                    Vec<crate::datadogV2::model::TelemetryQuotaNotificationThreshold>,
                > = None;
                let mut origin: Option<crate::datadogV2::model::TelemetryQuotaOrigin> = None;
                let mut sampling_rate: Option<i32> = None;
                let mut sampling_threshold: Option<i32> = None;
                let mut status: Option<crate::datadogV2::model::TelemetryQuotaStatus> = None;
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
                        "created_by" => {
                            if v.is_null() {
                                continue;
                            }
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dropping_threshold" => {
                            if v.is_null() {
                                continue;
                            }
                            dropping_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "granularity" => {
                            granularity =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _granularity) = granularity {
                                match _granularity {
                                    crate::datadogV2::model::TelemetryQuotaGranularity::UnparsedObject(_granularity) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "limit" => {
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notification_thresholds" => {
                            notification_thresholds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "origin" => {
                            origin = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _origin) = origin {
                                match _origin {
                                    crate::datadogV2::model::TelemetryQuotaOrigin::UnparsedObject(_origin) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "sampling_rate" => {
                            if v.is_null() {
                                continue;
                            }
                            sampling_rate =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampling_threshold" => {
                            if v.is_null() {
                                continue;
                            }
                            sampling_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::TelemetryQuotaStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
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
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let granularity =
                    granularity.ok_or_else(|| M::Error::missing_field("granularity"))?;
                let limit = limit.ok_or_else(|| M::Error::missing_field("limit"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let notification_thresholds = notification_thresholds
                    .ok_or_else(|| M::Error::missing_field("notification_thresholds"))?;
                let origin = origin.ok_or_else(|| M::Error::missing_field("origin"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;

                let content = TelemetryQuotaAttributes {
                    created_at,
                    created_by,
                    dropping_threshold,
                    enabled,
                    granularity,
                    limit,
                    name,
                    notification_thresholds,
                    origin,
                    sampling_rate,
                    sampling_threshold,
                    status,
                    updated_at,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TelemetryQuotaAttributesVisitor)
    }
}
