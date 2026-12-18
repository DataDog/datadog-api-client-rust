// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Metric binding within an additional holdout metric group.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentsHoldoutMetricGroupMetricV2 {
    /// Optional guardrail cutoff threshold between 0 and 1.
    #[serde(
        rename = "guardrail_cutoff",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub guardrail_cutoff: Option<Option<f64>>,
    /// UUID of the metric.
    #[serde(rename = "metric_id")]
    pub metric_id: uuid::Uuid,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ExperimentsHoldoutMetricGroupMetricV2 {
    pub fn new(metric_id: uuid::Uuid) -> ExperimentsHoldoutMetricGroupMetricV2 {
        ExperimentsHoldoutMetricGroupMetricV2 {
            guardrail_cutoff: None,
            metric_id,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn guardrail_cutoff(mut self, value: Option<f64>) -> Self {
        self.guardrail_cutoff = Some(value);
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

impl<'de> Deserialize<'de> for ExperimentsHoldoutMetricGroupMetricV2 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ExperimentsHoldoutMetricGroupMetricV2Visitor;
        impl<'a> Visitor<'a> for ExperimentsHoldoutMetricGroupMetricV2Visitor {
            type Value = ExperimentsHoldoutMetricGroupMetricV2;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut guardrail_cutoff: Option<Option<f64>> = None;
                let mut metric_id: Option<uuid::Uuid> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "guardrail_cutoff" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            guardrail_cutoff =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metric_id" => {
                            metric_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let metric_id = metric_id.ok_or_else(|| M::Error::missing_field("metric_id"))?;

                let content = ExperimentsHoldoutMetricGroupMetricV2 {
                    guardrail_cutoff,
                    metric_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ExperimentsHoldoutMetricGroupMetricV2Visitor)
    }
}
