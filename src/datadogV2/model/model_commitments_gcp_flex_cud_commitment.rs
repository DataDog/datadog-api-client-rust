// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// GCP Flex committed use discount details.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CommitmentsGcpFlexCUDCommitment {
    /// The unique identifier of the commitment.
    #[serde(rename = "commitment_id")]
    pub commitment_id: String,
    /// The hourly committed spend for the commitment. Omitted when the metadata export is unavailable.
    #[serde(rename = "committed_spend_per_hour")]
    pub committed_spend_per_hour: Option<f64>,
    /// The SKU description of the commitment. Omitted when the metadata export is unavailable.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// The expiration date of the commitment. Omitted when unknown.
    #[serde(rename = "expiration_date")]
    pub expiration_date: Option<String>,
    /// The start date of the commitment. Omitted when unknown.
    #[serde(rename = "start_date")]
    pub start_date: Option<String>,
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

impl CommitmentsGcpFlexCUDCommitment {
    pub fn new(commitment_id: String) -> CommitmentsGcpFlexCUDCommitment {
        CommitmentsGcpFlexCUDCommitment {
            commitment_id,
            committed_spend_per_hour: None,
            description: None,
            expiration_date: None,
            start_date: None,
            term_length_months: None,
            utilization: None,
            _unparsed: false,
        }
    }

    pub fn committed_spend_per_hour(mut self, value: f64) -> Self {
        self.committed_spend_per_hour = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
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

    pub fn utilization(mut self, value: f64) -> Self {
        self.utilization = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for CommitmentsGcpFlexCUDCommitment {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CommitmentsGcpFlexCUDCommitmentVisitor;
        impl<'a> Visitor<'a> for CommitmentsGcpFlexCUDCommitmentVisitor {
            type Value = CommitmentsGcpFlexCUDCommitment;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut commitment_id: Option<String> = None;
                let mut committed_spend_per_hour: Option<f64> = None;
                let mut description: Option<String> = None;
                let mut expiration_date: Option<String> = None;
                let mut start_date: Option<String> = None;
                let mut term_length_months: Option<i64> = None;
                let mut utilization: Option<f64> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expiration_date" => {
                            if v.is_null() {
                                continue;
                            }
                            expiration_date =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "start_date" => {
                            if v.is_null() {
                                continue;
                            }
                            start_date = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let commitment_id =
                    commitment_id.ok_or_else(|| M::Error::missing_field("commitment_id"))?;

                let content = CommitmentsGcpFlexCUDCommitment {
                    commitment_id,
                    committed_spend_per_hour,
                    description,
                    expiration_date,
                    start_date,
                    term_length_months,
                    utilization,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CommitmentsGcpFlexCUDCommitmentVisitor)
    }
}
