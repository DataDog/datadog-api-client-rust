// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The current technical health of the journey, evaluated from its contributing signals. Technical health is separate from journey conversion and observed user outcomes. An unknown or no-data state doesn't indicate a specific cause.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DemJourneyState {
    /// The overall technical health category of the journey, such as `good`. The list of categories can expand, so don't treat unrecognized values as healthy.
    #[serde(rename = "kind")]
    pub kind: Option<String>,
    /// The time of the most recent change to the health category, if available. This value doesn't reflect when each contributing metric was observed.
    #[serde(rename = "last_changed_at")]
    pub last_changed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The technical signals that contribute to this health state. This list doesn't include every configured relationship and isn't a count of triggered monitors.
    #[serde(rename = "signals")]
    pub signals: Option<Vec<crate::datadogV2::model::DemJourneySignal>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DemJourneyState {
    pub fn new() -> DemJourneyState {
        DemJourneyState {
            kind: None,
            last_changed_at: None,
            signals: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn kind(mut self, value: String) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn last_changed_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.last_changed_at = Some(value);
        self
    }

    pub fn signals(mut self, value: Vec<crate::datadogV2::model::DemJourneySignal>) -> Self {
        self.signals = Some(value);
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

impl Default for DemJourneyState {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for DemJourneyState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DemJourneyStateVisitor;
        impl<'a> Visitor<'a> for DemJourneyStateVisitor {
            type Value = DemJourneyState;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut kind: Option<String> = None;
                let mut last_changed_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut signals: Option<Vec<crate::datadogV2::model::DemJourneySignal>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "kind" => {
                            if v.is_null() {
                                continue;
                            }
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_changed_at" => {
                            if v.is_null() {
                                continue;
                            }
                            last_changed_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "signals" => {
                            if v.is_null() {
                                continue;
                            }
                            signals = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = DemJourneyState {
                    kind,
                    last_changed_at,
                    signals,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DemJourneyStateVisitor)
    }
}
