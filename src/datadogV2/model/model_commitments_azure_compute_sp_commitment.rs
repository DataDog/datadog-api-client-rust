// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Azure Compute Savings Plan commitment details.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CommitmentsAzureComputeSPCommitment {
    /// The display name of the Azure Savings Plan.
    #[serde(rename = "benefit_name")]
    pub benefit_name: String,
    /// The unique identifier of the Savings Plan.
    #[serde(rename = "commitment_id")]
    pub commitment_id: String,
    /// The hourly committed spend for the Savings Plan.
    #[serde(rename = "committed_spend_per_hour")]
    pub committed_spend_per_hour: Option<f64>,
    /// The expiration date of the commitment.
    #[serde(rename = "expiration_date")]
    pub expiration_date: Option<String>,
    /// The Azure Savings Plan type, `Compute` or `Database`, based on the product order name. Omitted when
    /// the type can't be classified.
    #[serde(rename = "savings_plan_type")]
    pub savings_plan_type: Option<String>,
    /// The start date of the commitment.
    #[serde(rename = "start_date")]
    pub start_date: Option<String>,
    /// Status of an Azure Savings Plan.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::CommitmentsAzureSPStatus,
    /// The commitment term in whole months. Omitted when the term is unknown.
    #[serde(rename = "term_length_months")]
    pub term_length_months: Option<i64>,
    /// The utilization percentage of the commitment, from 0 to 100.
    #[serde(rename = "utilization")]
    pub utilization: Option<f64>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CommitmentsAzureComputeSPCommitment {
    pub fn new(
        benefit_name: String,
        commitment_id: String,
        status: crate::datadogV2::model::CommitmentsAzureSPStatus,
    ) -> CommitmentsAzureComputeSPCommitment {
        CommitmentsAzureComputeSPCommitment {
            benefit_name,
            commitment_id,
            committed_spend_per_hour: None,
            expiration_date: None,
            savings_plan_type: None,
            start_date: None,
            status,
            term_length_months: None,
            utilization: None,
            _unparsed: false,
        }
    }

    pub fn committed_spend_per_hour(mut self, value: f64) -> Self {
        self.committed_spend_per_hour = Some(value);
        self
    }

    pub fn expiration_date(mut self, value: String) -> Self {
        self.expiration_date = Some(value);
        self
    }

    pub fn savings_plan_type(mut self, value: String) -> Self {
        self.savings_plan_type = Some(value);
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

    pub fn utilization(mut self, value: f64) -> Self {
        self.utilization = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for CommitmentsAzureComputeSPCommitment {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CommitmentsAzureComputeSPCommitmentVisitor;
        impl<'a> Visitor<'a> for CommitmentsAzureComputeSPCommitmentVisitor {
            type Value = CommitmentsAzureComputeSPCommitment;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut benefit_name: Option<String> = None;
                let mut commitment_id: Option<String> = None;
                let mut committed_spend_per_hour: Option<f64> = None;
                let mut expiration_date: Option<String> = None;
                let mut savings_plan_type: Option<String> = None;
                let mut start_date: Option<String> = None;
                let mut status: Option<crate::datadogV2::model::CommitmentsAzureSPStatus> = None;
                let mut term_length_months: Option<i64> = None;
                let mut utilization: Option<f64> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "benefit_name" => {
                            benefit_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "commitment_id" => {
                            commitment_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "committed_spend_per_hour" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            committed_spend_per_hour =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expiration_date" => {
                            if v.is_null() {
                                continue;
                            }
                            expiration_date =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "savings_plan_type" => {
                            if v.is_null() {
                                continue;
                            }
                            savings_plan_type =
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
                                    crate::datadogV2::model::CommitmentsAzureSPStatus::UnparsedObject(_status) => {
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
                        "utilization" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            utilization =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let benefit_name =
                    benefit_name.ok_or_else(|| M::Error::missing_field("benefit_name"))?;
                let commitment_id =
                    commitment_id.ok_or_else(|| M::Error::missing_field("commitment_id"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = CommitmentsAzureComputeSPCommitment {
                    benefit_name,
                    commitment_id,
                    committed_spend_per_hour,
                    expiration_date,
                    savings_plan_type,
                    start_date,
                    status,
                    term_length_months,
                    utilization,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CommitmentsAzureComputeSPCommitmentVisitor)
    }
}
