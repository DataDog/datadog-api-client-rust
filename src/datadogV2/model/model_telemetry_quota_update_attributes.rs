// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of a telemetry quota to update. Omitted attributes keep their current values.
/// `origin` and `granularity` can't be changed.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TelemetryQuotaUpdateAttributes {
    /// The percentage of the limit above which all events are dropped, from 1 to 150. Must be
    /// greater than `sampling_threshold` when both are set. Send `0` to turn off dropping.
    #[serde(rename = "dropping_threshold")]
    pub dropping_threshold: Option<i32>,
    /// Whether the quota is enforced.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// The maximum number of events allowed in each quota window, from 1 to 1,000,000,000,000.
    #[serde(rename = "limit")]
    pub limit: Option<i64>,
    /// The name of the quota. At most 200 characters.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The notification thresholds of the quota. At most 10.
    #[serde(rename = "notification_thresholds")]
    pub notification_thresholds:
        Option<Vec<crate::datadogV2::model::TelemetryQuotaNotificationThreshold>>,
    /// The percentage of events to keep while the quota is sampling, from 1 to 99. Send `0`
    /// with `sampling_threshold` set to `0` to turn off sampling. Not supported for `metrics`
    /// quotas.
    #[serde(rename = "sampling_rate")]
    pub sampling_rate: Option<i32>,
    /// The percentage of the limit above which events are sampled, from 1 to 149. Send `0` with
    /// `sampling_rate` set to `0` to turn off sampling. Not supported for `metrics` quotas.
    #[serde(rename = "sampling_threshold")]
    pub sampling_threshold: Option<i32>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TelemetryQuotaUpdateAttributes {
    pub fn new() -> TelemetryQuotaUpdateAttributes {
        TelemetryQuotaUpdateAttributes {
            dropping_threshold: None,
            enabled: None,
            limit: None,
            name: None,
            notification_thresholds: None,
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

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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

impl Default for TelemetryQuotaUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for TelemetryQuotaUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TelemetryQuotaUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for TelemetryQuotaUpdateAttributesVisitor {
            type Value = TelemetryQuotaUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut dropping_threshold: Option<i32> = None;
                let mut enabled: Option<bool> = None;
                let mut limit: Option<i64> = None;
                let mut name: Option<String> = None;
                let mut notification_thresholds: Option<
                    Vec<crate::datadogV2::model::TelemetryQuotaNotificationThreshold>,
                > = None;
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
                        "limit" => {
                            if v.is_null() {
                                continue;
                            }
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notification_thresholds" => {
                            if v.is_null() {
                                continue;
                            }
                            notification_thresholds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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

                let content = TelemetryQuotaUpdateAttributes {
                    dropping_threshold,
                    enabled,
                    limit,
                    name,
                    notification_thresholds,
                    sampling_rate,
                    sampling_threshold,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TelemetryQuotaUpdateAttributesVisitor)
    }
}
