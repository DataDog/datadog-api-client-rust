// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Fields to update on a holdout. Omitted fields do not change; supplied lists replace their contents.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentsUpdateHoldoutV2RequestDataAttributes {
    /// Non-decision metric groups to set on the holdout.
    #[serde(rename = "additional_metric_groups")]
    pub additional_metric_groups: Option<Vec<crate::datadogV2::model::ExperimentsHoldoutMetricGroupV2>>,
    /// Primary and secondary decision metrics. Exactly one entry must have `is_primary` set to `true`.
    #[serde(rename = "decision_metrics")]
    pub decision_metrics: Option<Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems>>,
    /// Display name of the holdout.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Datadog split-by properties. Omit or supply an empty list for warehouse-backed holdouts.
    #[serde(rename = "split_by_properties")]
    pub split_by_properties: Option<Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesSplitByPropertiesItems>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool
}

impl ExperimentsUpdateHoldoutV2RequestDataAttributes {
    pub fn new() -> ExperimentsUpdateHoldoutV2RequestDataAttributes {
        ExperimentsUpdateHoldoutV2RequestDataAttributes {
            additional_metric_groups: None,
            decision_metrics: None,
            name: None,
            split_by_properties: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_metric_groups(
        mut self,
        value: Vec<crate::datadogV2::model::ExperimentsHoldoutMetricGroupV2>,
    ) -> Self {
        self.additional_metric_groups = Some(value);
        self
    }

    pub fn decision_metrics(
        mut self,
        value: Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems>,
    ) -> Self {
        self.decision_metrics = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn split_by_properties(
        mut self,
        value: Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesSplitByPropertiesItems>,
    ) -> Self {
        self.split_by_properties = Some(value);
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

impl Default for ExperimentsUpdateHoldoutV2RequestDataAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ExperimentsUpdateHoldoutV2RequestDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ExperimentsUpdateHoldoutV2RequestDataAttributesVisitor;
        impl<'a> Visitor<'a> for ExperimentsUpdateHoldoutV2RequestDataAttributesVisitor {
            type Value = ExperimentsUpdateHoldoutV2RequestDataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut additional_metric_groups: Option<
                    Vec<crate::datadogV2::model::ExperimentsHoldoutMetricGroupV2>,
                > = None;
                let mut decision_metrics: Option<Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems>> = None;
                let mut name: Option<String> = None;
                let mut split_by_properties: Option<Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesSplitByPropertiesItems>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "additional_metric_groups" => {
                            if v.is_null() {
                                continue;
                            }
                            additional_metric_groups =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "decision_metrics" => {
                            if v.is_null() {
                                continue;
                            }
                            decision_metrics =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "split_by_properties" => {
                            if v.is_null() {
                                continue;
                            }
                            split_by_properties =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ExperimentsUpdateHoldoutV2RequestDataAttributes {
                    additional_metric_groups,
                    decision_metrics,
                    name,
                    split_by_properties,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ExperimentsUpdateHoldoutV2RequestDataAttributesVisitor)
    }
}
