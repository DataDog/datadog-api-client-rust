// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for the resume investigation response.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ResumeInvestigationResponseDataAttributes {
    /// The number of the resumed attempt. The original run is attempt `0`, and resumed attempts are numbered from `1`.
    #[serde(rename = "attempt_number")]
    pub attempt_number: i32,
    /// The identifier of the job that runs the resumed attempt.
    #[serde(rename = "job_id")]
    pub job_id: String,
    /// The unique identifier of the follow-up message that starts the resumed attempt.
    #[serde(rename = "steer_request_uuid")]
    pub steer_request_uuid: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ResumeInvestigationResponseDataAttributes {
    pub fn new(
        attempt_number: i32,
        job_id: String,
        steer_request_uuid: String,
    ) -> ResumeInvestigationResponseDataAttributes {
        ResumeInvestigationResponseDataAttributes {
            attempt_number,
            job_id,
            steer_request_uuid,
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

impl<'de> Deserialize<'de> for ResumeInvestigationResponseDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ResumeInvestigationResponseDataAttributesVisitor;
        impl<'a> Visitor<'a> for ResumeInvestigationResponseDataAttributesVisitor {
            type Value = ResumeInvestigationResponseDataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attempt_number: Option<i32> = None;
                let mut job_id: Option<String> = None;
                let mut steer_request_uuid: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "attempt_number" => {
                            attempt_number =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "job_id" => {
                            job_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "steer_request_uuid" => {
                            steer_request_uuid =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let attempt_number =
                    attempt_number.ok_or_else(|| M::Error::missing_field("attempt_number"))?;
                let job_id = job_id.ok_or_else(|| M::Error::missing_field("job_id"))?;
                let steer_request_uuid = steer_request_uuid
                    .ok_or_else(|| M::Error::missing_field("steer_request_uuid"))?;

                let content = ResumeInvestigationResponseDataAttributes {
                    attempt_number,
                    job_id,
                    steer_request_uuid,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ResumeInvestigationResponseDataAttributesVisitor)
    }
}
