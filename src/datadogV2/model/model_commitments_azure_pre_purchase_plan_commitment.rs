// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Azure pre-purchase plan details. Costs are in the unit given by `meta.cost_unit`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CommitmentsAzurePrePurchasePlanCommitment {
    /// The product order ID of the plan.
    #[serde(rename = "commitment_id")]
    pub commitment_id: String,
    /// The purchase cost of the plan. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "cost")]
    pub cost: Option<f64>,
    /// The discount on the list value of the purchased units, from 0 to 100. `null` when it cannot be derived.
    #[serialize_always]
    #[serde(rename = "discount")]
    pub discount: Option<f64>,
    /// The last day of the plan. Omitted when unknown.
    #[serde(rename = "expiration_date")]
    pub expiration_date: Option<String>,
    /// The display name of the plan.
    #[serde(rename = "name")]
    pub name: String,
    /// The number of units purchased. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "purchased_units")]
    pub purchased_units: Option<f64>,
    /// The savings realized during the requested time range. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "realized_savings_in_period")]
    pub realized_savings_in_period: Option<f64>,
    /// The cost left to use at the end of the requested time range. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "remaining")]
    pub remaining: Option<f64>,
    /// The percentage of the cost left to use, from 0 to 100. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "remaining_percent")]
    pub remaining_percent: Option<f64>,
    /// The start date of the plan. Omitted when unknown.
    #[serde(rename = "start_date")]
    pub start_date: Option<String>,
    /// Status of an Azure pre-purchase plan. `null` when the expiration date is unknown.
    #[serialize_always]
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::CommitmentsAzurePrePurchasePlanStatus>,
    /// The plan term in whole months. Omitted when the term is unknown.
    #[serde(rename = "term_length_months")]
    pub term_length_months: Option<i64>,
    /// The Azure meter category of the plan.
    #[serde(rename = "type")]
    pub type_: String,
    /// The label of the purchased units. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "unit_label")]
    pub unit_label: Option<String>,
    /// The cost used from the purchase to the end of the requested time range. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "used")]
    pub used: Option<f64>,
    /// The cost used during the requested time range. `null` when unknown.
    #[serialize_always]
    #[serde(rename = "used_in_period")]
    pub used_in_period: Option<f64>,
    /// The cost an expired plan left unused. `0` for an active plan, and `null` when unknown.
    #[serialize_always]
    #[serde(rename = "wasted")]
    pub wasted: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CommitmentsAzurePrePurchasePlanCommitment {
    pub fn new(
        commitment_id: String,
        cost: Option<f64>,
        discount: Option<f64>,
        name: String,
        purchased_units: Option<f64>,
        realized_savings_in_period: Option<f64>,
        remaining: Option<f64>,
        remaining_percent: Option<f64>,
        status: Option<crate::datadogV2::model::CommitmentsAzurePrePurchasePlanStatus>,
        type_: String,
        unit_label: Option<String>,
        used: Option<f64>,
        used_in_period: Option<f64>,
        wasted: Option<f64>,
    ) -> CommitmentsAzurePrePurchasePlanCommitment {
        CommitmentsAzurePrePurchasePlanCommitment {
            commitment_id,
            cost,
            discount,
            expiration_date: None,
            name,
            purchased_units,
            realized_savings_in_period,
            remaining,
            remaining_percent,
            start_date: None,
            status,
            term_length_months: None,
            type_,
            unit_label,
            used,
            used_in_period,
            wasted,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn expiration_date(mut self, value: String) -> Self {
        self.expiration_date = Some(value);
        self
    }

    pub fn start_date(mut self, value: String) -> Self {
        self.start_date = Some(value);
        self
    }

    pub fn term_length_months(mut self, value: i64) -> Self {
        self.term_length_months = Some(value);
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

impl<'de> Deserialize<'de> for CommitmentsAzurePrePurchasePlanCommitment {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CommitmentsAzurePrePurchasePlanCommitmentVisitor;
        impl<'a> Visitor<'a> for CommitmentsAzurePrePurchasePlanCommitmentVisitor {
            type Value = CommitmentsAzurePrePurchasePlanCommitment;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut commitment_id: Option<String> = None;
                let mut cost: Option<Option<f64>> = None;
                let mut discount: Option<Option<f64>> = None;
                let mut expiration_date: Option<String> = None;
                let mut name: Option<String> = None;
                let mut purchased_units: Option<Option<f64>> = None;
                let mut realized_savings_in_period: Option<Option<f64>> = None;
                let mut remaining: Option<Option<f64>> = None;
                let mut remaining_percent: Option<Option<f64>> = None;
                let mut start_date: Option<String> = None;
                let mut status: Option<
                    Option<crate::datadogV2::model::CommitmentsAzurePrePurchasePlanStatus>,
                > = None;
                let mut term_length_months: Option<i64> = None;
                let mut type_: Option<String> = None;
                let mut unit_label: Option<Option<String>> = None;
                let mut used: Option<Option<f64>> = None;
                let mut used_in_period: Option<Option<f64>> = None;
                let mut wasted: Option<Option<f64>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "commitment_id" => {
                            commitment_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cost" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            cost = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "discount" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            discount = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expiration_date" => {
                            if v.is_null() {
                                continue;
                            }
                            expiration_date =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "purchased_units" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            purchased_units =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "realized_savings_in_period" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            realized_savings_in_period =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "remaining" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            remaining = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "remaining_percent" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            remaining_percent =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "start_date" => {
                            if v.is_null() {
                                continue;
                            }
                            start_date = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    Some(crate::datadogV2::model::CommitmentsAzurePrePurchasePlanStatus::UnparsedObject(_status)) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "term_length_months" => {
                            if v.is_null() {
                                continue;
                            }
                            term_length_months =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "unit_label" => {
                            unit_label = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "used" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            used = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "used_in_period" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            used_in_period =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "wasted" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            wasted = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let commitment_id =
                    commitment_id.ok_or_else(|| M::Error::missing_field("commitment_id"))?;
                let cost = cost.ok_or_else(|| M::Error::missing_field("cost"))?;
                let discount = discount.ok_or_else(|| M::Error::missing_field("discount"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let purchased_units =
                    purchased_units.ok_or_else(|| M::Error::missing_field("purchased_units"))?;
                let realized_savings_in_period = realized_savings_in_period
                    .ok_or_else(|| M::Error::missing_field("realized_savings_in_period"))?;
                let remaining = remaining.ok_or_else(|| M::Error::missing_field("remaining"))?;
                let remaining_percent = remaining_percent
                    .ok_or_else(|| M::Error::missing_field("remaining_percent"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;
                let unit_label = unit_label.ok_or_else(|| M::Error::missing_field("unit_label"))?;
                let used = used.ok_or_else(|| M::Error::missing_field("used"))?;
                let used_in_period =
                    used_in_period.ok_or_else(|| M::Error::missing_field("used_in_period"))?;
                let wasted = wasted.ok_or_else(|| M::Error::missing_field("wasted"))?;

                let content = CommitmentsAzurePrePurchasePlanCommitment {
                    commitment_id,
                    cost,
                    discount,
                    expiration_date,
                    name,
                    purchased_units,
                    realized_savings_in_period,
                    remaining,
                    remaining_percent,
                    start_date,
                    status,
                    term_length_months,
                    type_,
                    unit_label,
                    used,
                    used_in_period,
                    wasted,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CommitmentsAzurePrePurchasePlanCommitmentVisitor)
    }
}
