// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Estimated daily savings if the recommendation is applied, the same amount as the
/// `@potential_daily_savings` attribute. Multiply by 30 for a monthly amount or by 365 for a yearly
/// amount. For the amount in the currency of the cloud bill, add
/// `@potential_daily_savings_details.bill.*` to the search `projection`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CostRecommendationDataAttributesPotentialDailySavings {
    /// Numeric amount of the potential daily savings.
    #[serde(rename = "amount")]
    pub amount: Option<f64>,
    /// ISO 4217 currency code for the amount, the organization's Cloud Cost Management display currency
    /// (the `@potential_daily_savings_currency` attribute). It is the same currency as `daily_cost` and
    /// the monetary computes of `AggregateCostRecommendations`.
    #[serde(rename = "currency")]
    pub currency: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CostRecommendationDataAttributesPotentialDailySavings {
    pub fn new() -> CostRecommendationDataAttributesPotentialDailySavings {
        CostRecommendationDataAttributesPotentialDailySavings {
            amount: None,
            currency: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn currency(mut self, value: String) -> Self {
        self.currency = Some(value);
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

impl Default for CostRecommendationDataAttributesPotentialDailySavings {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for CostRecommendationDataAttributesPotentialDailySavings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CostRecommendationDataAttributesPotentialDailySavingsVisitor;
        impl<'a> Visitor<'a> for CostRecommendationDataAttributesPotentialDailySavingsVisitor {
            type Value = CostRecommendationDataAttributesPotentialDailySavings;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut amount: Option<f64> = None;
                let mut currency: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "amount" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            amount = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "currency" => {
                            if v.is_null() {
                                continue;
                            }
                            currency = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = CostRecommendationDataAttributesPotentialDailySavings {
                    amount,
                    currency,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CostRecommendationDataAttributesPotentialDailySavingsVisitor)
    }
}
