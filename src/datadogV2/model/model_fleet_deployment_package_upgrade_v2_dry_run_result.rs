// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Validation result of a package upgrade deployment dry run. Populated only when
/// `dry_run` is `true` on `POST /api/v2/fleet/deployments/upgrade`; absent on real
/// deployments and list responses.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FleetDeploymentPackageUpgradeV2DryRunResult {
    /// Breakdown of ineligible host counts by reason. Only includes reasons with a
    /// non-zero count. Absent from the response when no targeted host is ineligible.
    #[serde(rename = "non_upgradable_by_reason")]
    pub non_upgradable_by_reason: Option<std::collections::BTreeMap<String, i64>>,
    /// Number of targeted hosts that are not eligible for this package upgrade.
    #[serde(rename = "non_upgradable_hosts")]
    pub non_upgradable_hosts: Option<i64>,
    /// Whether the target packages and versions passed catalog validation.
    #[serde(rename = "packages_validated")]
    pub packages_validated: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FleetDeploymentPackageUpgradeV2DryRunResult {
    pub fn new() -> FleetDeploymentPackageUpgradeV2DryRunResult {
        FleetDeploymentPackageUpgradeV2DryRunResult {
            non_upgradable_by_reason: None,
            non_upgradable_hosts: None,
            packages_validated: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn non_upgradable_by_reason(
        mut self,
        value: std::collections::BTreeMap<String, i64>,
    ) -> Self {
        self.non_upgradable_by_reason = Some(value);
        self
    }

    pub fn non_upgradable_hosts(mut self, value: i64) -> Self {
        self.non_upgradable_hosts = Some(value);
        self
    }

    pub fn packages_validated(mut self, value: bool) -> Self {
        self.packages_validated = Some(value);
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

impl Default for FleetDeploymentPackageUpgradeV2DryRunResult {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for FleetDeploymentPackageUpgradeV2DryRunResult {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FleetDeploymentPackageUpgradeV2DryRunResultVisitor;
        impl<'a> Visitor<'a> for FleetDeploymentPackageUpgradeV2DryRunResultVisitor {
            type Value = FleetDeploymentPackageUpgradeV2DryRunResult;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut non_upgradable_by_reason: Option<std::collections::BTreeMap<String, i64>> =
                    None;
                let mut non_upgradable_hosts: Option<i64> = None;
                let mut packages_validated: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "non_upgradable_by_reason" => {
                            if v.is_null() {
                                continue;
                            }
                            non_upgradable_by_reason =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "non_upgradable_hosts" => {
                            if v.is_null() {
                                continue;
                            }
                            non_upgradable_hosts =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "packages_validated" => {
                            if v.is_null() {
                                continue;
                            }
                            packages_validated =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = FleetDeploymentPackageUpgradeV2DryRunResult {
                    non_upgradable_by_reason,
                    non_upgradable_hosts,
                    packages_validated,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FleetDeploymentPackageUpgradeV2DryRunResultVisitor)
    }
}
