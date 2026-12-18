// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A technical signal that contributes to the journey's health state. A configured association with the journey doesn't guarantee that a signal appears in this response.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DemJourneySignal {
    /// Optional signal-specific details. Only details applicable to the signal type and available in this response are populated.
    #[serde(rename = "detail")]
    pub detail: Option<crate::datadogV2::model::DemJourneySignalDetail>,
    /// The ID of the contributing SLO, not the ID of the related test, test suite, or RUM operation.
    #[serde(rename = "signal_ref")]
    pub signal_ref: Option<String>,
    /// The type of the contributing SLO, such as `test_suite_slo` or `operation_slo`.
    #[serde(rename = "signal_type")]
    pub signal_type: Option<String>,
    /// The evaluated status of this signal, such as `ok`. An unknown or no-data status doesn't indicate an execution result or a specific cause.
    #[serde(rename = "status")]
    pub status: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DemJourneySignal {
    pub fn new() -> DemJourneySignal {
        DemJourneySignal {
            detail: None,
            signal_ref: None,
            signal_type: None,
            status: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn detail(mut self, value: crate::datadogV2::model::DemJourneySignalDetail) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn signal_ref(mut self, value: String) -> Self {
        self.signal_ref = Some(value);
        self
    }

    pub fn signal_type(mut self, value: String) -> Self {
        self.signal_type = Some(value);
        self
    }

    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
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

impl Default for DemJourneySignal {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for DemJourneySignal {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DemJourneySignalVisitor;
        impl<'a> Visitor<'a> for DemJourneySignalVisitor {
            type Value = DemJourneySignal;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut detail: Option<crate::datadogV2::model::DemJourneySignalDetail> = None;
                let mut signal_ref: Option<String> = None;
                let mut signal_type: Option<String> = None;
                let mut status: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "detail" => {
                            if v.is_null() {
                                continue;
                            }
                            detail = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "signal_ref" => {
                            if v.is_null() {
                                continue;
                            }
                            signal_ref = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "signal_type" => {
                            if v.is_null() {
                                continue;
                            }
                            signal_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = DemJourneySignal {
                    detail,
                    signal_ref,
                    signal_type,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DemJourneySignalVisitor)
    }
}
