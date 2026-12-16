// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of a new telemetry quota. To sample events, set both `sampling_rate` and
/// `sampling_threshold`; sampling isn't supported for `metrics` quotas.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TelemetryQuotaCreateAttributes {
    /// The percentage of the limit above which all events are dropped, from 1 to 150. Must be
    /// greater than `sampling_threshold` when both are set.
    #[serde(rename = "dropping_threshold")]
    pub dropping_threshold: Option<i32>,
    /// Whether the quota is enforced. Defaults to `true`.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// The length of the quota window: `daily` or `monthly`. Set when the quota is created; it
    /// can't be changed.
    #[serde(rename = "granularity")]
    pub granularity: crate::datadogV2::model::TelemetryQuotaGranularity,
    /// The maximum number of events allowed in each quota window, from 1 to 1,000,000,000,000.
    #[serde(rename = "limit")]
    pub limit: i64,
    /// The name of the quota. At most 200 characters.
    #[serde(rename = "name")]
    pub name: String,
    /// The notification thresholds of the quota. At most 10.
    #[serde(rename = "notification_thresholds")]
    pub notification_thresholds:
        Option<Vec<crate::datadogV2::model::TelemetryQuotaNotificationThreshold>>,
    /// The telemetry source the quota applies to. Set when the quota is created; it can't be changed.
    #[serde(rename = "origin")]
    pub origin: crate::datadogV2::model::TelemetryQuotaOrigin,
    /// The percentage of events to keep while the quota is sampling, from 1 to 99. Requires
    /// `sampling_threshold`. Not supported for `metrics` quotas.
    #[serde(rename = "sampling_rate")]
    pub sampling_rate: Option<i32>,
    /// The percentage of the limit above which events are sampled, from 1 to 149. Requires
    /// `sampling_rate`. Not supported for `metrics` quotas.
    #[serde(rename = "sampling_threshold")]
    pub sampling_threshold: Option<i32>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TelemetryQuotaCreateAttributes {
    pub fn new(
        granularity: crate::datadogV2::model::TelemetryQuotaGranularity,
        limit: i64,
        name: String,
        origin: crate::datadogV2::model::TelemetryQuotaOrigin,
    ) -> TelemetryQuotaCreateAttributes {
        TelemetryQuotaCreateAttributes {
            dropping_threshold: None,
            enabled: None,
            granularity,
            limit,
            name,
            notification_thresholds: None,
            origin,
            sampling_rate: None,
            sampling_threshold: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn dropping_threshold(mut self, value: i32) -> Self {
        self.dropping_threshold = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn notification_thresholds(
        mut self,
        value: Vec<crate::datadogV2::model::TelemetryQuotaNotificationThreshold>,
    ) -> Self {
        self.notification_thresholds = Some(value);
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

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for TelemetryQuotaCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TelemetryQuotaCreateAttributesVisitor;
        impl<'a> Visitor<'a> for TelemetryQuotaCreateAttributesVisitor {
            type Value = TelemetryQuotaCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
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
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "dropping_threshold" => {
                            if v.is_null() {
                                continue;
                            }
                            dropping_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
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
                            if v.is_null() {
                                continue;
                            }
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let granularity =
                    granularity.ok_or_else(|| M::Error::missing_field("granularity"))?;
                let limit = limit.ok_or_else(|| M::Error::missing_field("limit"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let origin = origin.ok_or_else(|| M::Error::missing_field("origin"))?;

                let content = TelemetryQuotaCreateAttributes {
                    dropping_threshold,
                    enabled,
                    granularity,
                    limit,
                    name,
                    notification_thresholds,
                    origin,
                    sampling_rate,
                    sampling_threshold,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TelemetryQuotaCreateAttributesVisitor)
    }
}
