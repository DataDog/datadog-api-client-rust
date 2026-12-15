// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Monitor configuration options for data jobs queries.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MonitorFormulaAndFunctionDataJobsMonitorOptions {
    /// Deprecated compatibility option retained for existing configurations.
    /// Has no effect without organization-level enablement; contact Datadog Support before new use.
    /// Preserve existing values until a coordinated migration is available.
    /// Alert separately for each failed run instead of on the count of trailing failures.
    /// Only supported for `failed_runs` monitors with the `aastra` query dialect. It requires
    /// a `> 0` threshold with no warning threshold, an evaluation window of at most two days,
    /// and renotification disabled.
    #[deprecated]
    #[serde(rename = "alert_on_every_failure")]
    pub alert_on_every_failure: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MonitorFormulaAndFunctionDataJobsMonitorOptions {
    pub fn new() -> MonitorFormulaAndFunctionDataJobsMonitorOptions {
        #[allow(deprecated)]
        MonitorFormulaAndFunctionDataJobsMonitorOptions {
            alert_on_every_failure: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn alert_on_every_failure(mut self, value: bool) -> Self {
        self.alert_on_every_failure = Some(value);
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

impl Default for MonitorFormulaAndFunctionDataJobsMonitorOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for MonitorFormulaAndFunctionDataJobsMonitorOptions {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MonitorFormulaAndFunctionDataJobsMonitorOptionsVisitor;
        impl<'a> Visitor<'a> for MonitorFormulaAndFunctionDataJobsMonitorOptionsVisitor {
            type Value = MonitorFormulaAndFunctionDataJobsMonitorOptions;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut alert_on_every_failure: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "alert_on_every_failure" => {
                            if v.is_null() {
                                continue;
                            }
                            alert_on_every_failure =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                #[allow(deprecated)]
                let content = MonitorFormulaAndFunctionDataJobsMonitorOptions {
                    alert_on_every_failure,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MonitorFormulaAndFunctionDataJobsMonitorOptionsVisitor)
    }
}
