// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The latest run of one step of a rule execution. `evaluation` computes the outcomes of the rule; `indexing` makes them visible in scores and campaigns.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuleExecutionLifecycle {
    /// End time of the latest run. Omitted while it runs.
    #[serde(rename = "completed_at")]
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Start time of the latest successful run.
    #[serde(rename = "last_successful_started_at")]
    pub last_successful_started_at: Option<chrono::DateTime<chrono::Utc>>,
    /// True when the latest run has been `running` for too long and has probably stopped.
    #[serde(rename = "stale")]
    pub stale: bool,
    /// Start time of the latest run.
    #[serde(rename = "started_at")]
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Status of the latest run, such as `running`, `success`, or `error`.
    #[serde(rename = "status")]
    pub status: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RuleExecutionLifecycle {
    pub fn new(stale: bool, status: String) -> RuleExecutionLifecycle {
        RuleExecutionLifecycle {
            completed_at: None,
            last_successful_started_at: None,
            stale,
            started_at: None,
            status,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn completed_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.completed_at = Some(value);
        self
    }

    pub fn last_successful_started_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.last_successful_started_at = Some(value);
        self
    }

    pub fn started_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.started_at = Some(value);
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

impl<'de> Deserialize<'de> for RuleExecutionLifecycle {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RuleExecutionLifecycleVisitor;
        impl<'a> Visitor<'a> for RuleExecutionLifecycleVisitor {
            type Value = RuleExecutionLifecycle;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut completed_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut last_successful_started_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut stale: Option<bool> = None;
                let mut started_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut status: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "completed_at" => {
                            if v.is_null() {
                                continue;
                            }
                            completed_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_successful_started_at" => {
                            if v.is_null() {
                                continue;
                            }
                            last_successful_started_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "stale" => {
                            stale = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "started_at" => {
                            if v.is_null() {
                                continue;
                            }
                            started_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let stale = stale.ok_or_else(|| M::Error::missing_field("stale"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = RuleExecutionLifecycle {
                    completed_at,
                    last_successful_started_at,
                    stale,
                    started_at,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RuleExecutionLifecycleVisitor)
    }
}
