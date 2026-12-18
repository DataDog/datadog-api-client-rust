// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Shared statistical analysis settings for both holdout phases.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentsHoldoutAnalysisPlanV2Attributes {
    /// Parameters of the prior distribution to use for Bayesian analysis.
    #[serde(rename = "bayesian_prior")]
    pub bayesian_prior: Option<
        crate::datadogV2::model::ExperimentsAnalysisPlanWriteV2RequestDataAttributesBayesianPrior,
    >,
    /// Statistical method used to calculate the experiment results.
    #[serde(rename = "confidence_interval_method")]
    pub confidence_interval_method: Option<
        crate::datadogV2::model::ExperimentsAnalysisPlanV2DTODataAttributesConfidenceIntervalMethod,
    >,
    /// Statistical confidence level, greater than 0.5 and less than 1.
    #[serde(rename = "confidence_level")]
    pub confidence_level: Option<f64>,
    /// Whether CUPED variance reduction is enabled.
    #[serde(rename = "is_cuped_enabled")]
    pub is_cuped_enabled: Option<bool>,
    /// Whether preferential Bonferroni multiple testing correction is enabled.
    #[serde(rename = "is_multiple_testing_correction_enabled")]
    pub is_multiple_testing_correction_enabled: Option<bool>,
    /// Weight assigned to the primary metric for preferential Bonferroni correction, greater than 0 and less than 1.
    #[serde(rename = "preferential_bonferroni_primary_metric_weight")]
    pub preferential_bonferroni_primary_metric_weight: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ExperimentsHoldoutAnalysisPlanV2Attributes {
    pub fn new() -> ExperimentsHoldoutAnalysisPlanV2Attributes {
        ExperimentsHoldoutAnalysisPlanV2Attributes {
            bayesian_prior: None,
            confidence_interval_method: None,
            confidence_level: None,
            is_cuped_enabled: None,
            is_multiple_testing_correction_enabled: None,
            preferential_bonferroni_primary_metric_weight: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn bayesian_prior(
        mut self,
        value: crate::datadogV2::model::ExperimentsAnalysisPlanWriteV2RequestDataAttributesBayesianPrior,
    ) -> Self {
        self.bayesian_prior = Some(value);
        self
    }

    pub fn confidence_interval_method(
        mut self,
        value: crate::datadogV2::model::ExperimentsAnalysisPlanV2DTODataAttributesConfidenceIntervalMethod,
    ) -> Self {
        self.confidence_interval_method = Some(value);
        self
    }

    pub fn confidence_level(mut self, value: f64) -> Self {
        self.confidence_level = Some(value);
        self
    }

    pub fn is_cuped_enabled(mut self, value: bool) -> Self {
        self.is_cuped_enabled = Some(value);
        self
    }

    pub fn is_multiple_testing_correction_enabled(mut self, value: bool) -> Self {
        self.is_multiple_testing_correction_enabled = Some(value);
        self
    }

    pub fn preferential_bonferroni_primary_metric_weight(mut self, value: f64) -> Self {
        self.preferential_bonferroni_primary_metric_weight = Some(value);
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

impl Default for ExperimentsHoldoutAnalysisPlanV2Attributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ExperimentsHoldoutAnalysisPlanV2Attributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ExperimentsHoldoutAnalysisPlanV2AttributesVisitor;
        impl<'a> Visitor<'a> for ExperimentsHoldoutAnalysisPlanV2AttributesVisitor {
            type Value = ExperimentsHoldoutAnalysisPlanV2Attributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut bayesian_prior: Option<crate::datadogV2::model::ExperimentsAnalysisPlanWriteV2RequestDataAttributesBayesianPrior> = None;
                let mut confidence_interval_method: Option<crate::datadogV2::model::ExperimentsAnalysisPlanV2DTODataAttributesConfidenceIntervalMethod> = None;
                let mut confidence_level: Option<f64> = None;
                let mut is_cuped_enabled: Option<bool> = None;
                let mut is_multiple_testing_correction_enabled: Option<bool> = None;
                let mut preferential_bonferroni_primary_metric_weight: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "bayesian_prior" => {
                            if v.is_null() {
                                continue;
                            }
                            bayesian_prior =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "confidence_interval_method" => {
                            if v.is_null() {
                                continue;
                            }
                            confidence_interval_method =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _confidence_interval_method) =
                                confidence_interval_method
                            {
                                match _confidence_interval_method {
                                    crate::datadogV2::model::ExperimentsAnalysisPlanV2DTODataAttributesConfidenceIntervalMethod::UnparsedObject(_confidence_interval_method) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "confidence_level" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            confidence_level =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_cuped_enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            is_cuped_enabled =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_multiple_testing_correction_enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            is_multiple_testing_correction_enabled =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "preferential_bonferroni_primary_metric_weight" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            preferential_bonferroni_primary_metric_weight =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ExperimentsHoldoutAnalysisPlanV2Attributes {
                    bayesian_prior,
                    confidence_interval_method,
                    confidence_level,
                    is_cuped_enabled,
                    is_multiple_testing_correction_enabled,
                    preferential_bonferroni_primary_metric_weight,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ExperimentsHoldoutAnalysisPlanV2AttributesVisitor)
    }
}
