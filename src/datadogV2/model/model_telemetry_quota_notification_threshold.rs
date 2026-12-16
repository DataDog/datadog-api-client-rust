// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A usage percentage at which notifications are sent, and the targets that receive them.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TelemetryQuotaNotificationThreshold {
    /// The notification targets, such as `@user@example.com` or `@slack-channel`. Between 1 and 10
    /// targets, each at most 200 characters.
    #[serde(rename = "targets")]
    pub targets: Vec<String>,
    /// The percentage of the quota limit at which notifications are sent, from 0 to 150. Each
    /// threshold of a quota must be unique.
    #[serde(rename = "threshold")]
    pub threshold: i32,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TelemetryQuotaNotificationThreshold {
    pub fn new(targets: Vec<String>, threshold: i32) -> TelemetryQuotaNotificationThreshold {
        TelemetryQuotaNotificationThreshold {
            targets,
            threshold,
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

impl<'de> Deserialize<'de> for TelemetryQuotaNotificationThreshold {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TelemetryQuotaNotificationThresholdVisitor;
        impl<'a> Visitor<'a> for TelemetryQuotaNotificationThresholdVisitor {
            type Value = TelemetryQuotaNotificationThreshold;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut targets: Option<Vec<String>> = None;
                let mut threshold: Option<i32> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "targets" => {
                            targets = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "threshold" => {
                            threshold = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let targets = targets.ok_or_else(|| M::Error::missing_field("targets"))?;
                let threshold = threshold.ok_or_else(|| M::Error::missing_field("threshold"))?;

                let content = TelemetryQuotaNotificationThreshold {
                    targets,
                    threshold,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TelemetryQuotaNotificationThresholdVisitor)
    }
}
