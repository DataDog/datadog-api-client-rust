// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes to change.
/// Omitted attributes keep their current values.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleUpdateAttributes {
    /// The category of the misconfiguration that the rule detects.
    /// - `access_control`: Access to resources.
    /// - `availability`: Resilience and uptime of resources.
    /// - `backup`: Backups, snapshots, and versioning.
    /// - `best_practices`: General configuration practices.
    /// - `bill_of_materials`: Inventory of the components that the configuration declares.
    /// - `build_process`: Build and image instructions.
    /// - `encryption`: Encryption of data at rest and in transit.
    /// - `insecure_configurations`: Settings that weaken security.
    /// - `insecure_defaults`: Default values that weaken security.
    /// - `least_privilege`: Permissions broader than the resource needs.
    /// - `networking_and_firewall`: Network exposure and firewall rules.
    /// - `observability`: Logging, monitoring, and auditing.
    /// - `resource_management`: Resource limits and quotas.
    /// - `secret_management`: Secrets and credentials in the configuration.
    /// - `structure_and_semantics`: Syntax and structure of the configuration.
    /// - `supply_chain`: Origin and integrity of dependencies and images.
    #[serde(rename = "category")]
    pub category: Option<crate::datadogV2::model::SecurityIaCCustomRuleCategory>,
    /// The CWE (Common Weakness Enumeration) ID of the weakness that the rule detects, in the `CWE-<number>` format. An empty string removes it.
    #[serde(rename = "cwe_id")]
    pub cwe_id: Option<String>,
    /// What the rule detects and why it matters, at most 10,000 bytes in UTF-8.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// `true` to publish the rule, so that scans run it.
    /// `false` to unpublish it, so that scans skip it.
    #[serde(rename = "is_published")]
    pub is_published: Option<bool>,
    /// The display name of the rule, between 1 and 60 bytes in UTF-8.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The IaC (Infrastructure as Code) platform of the files that the rule scans.
    /// - `ansible`: Ansible playbooks.
    /// - `cicd`: GitHub Actions workflows.
    /// - `cloudformation`: AWS CloudFormation templates.
    /// - `docker_compose`: Docker Compose files.
    /// - `dockerfile`: Dockerfiles.
    /// - `kubernetes`: Kubernetes manifests.
    /// - `terraform`: Terraform configuration files.
    ///
    /// List operations filter on it with `filter[platform]=terraform`.
    #[serde(rename = "platform")]
    pub platform: Option<crate::datadogV2::model::SecurityIaCCustomRulePlatform>,
    /// The cloud or service provider that the rule targets, at most 64 bytes in UTF-8, for example `aws`. An empty string removes it.
    #[serde(rename = "provider")]
    pub provider: Option<String>,
    /// The Rego source of the rule, in plain text, at most 75,000 bytes in UTF-8.
    #[serde(rename = "rego_query")]
    pub rego_query: Option<String>,
    /// An example IaC file, in plain text, at most 75,000 bytes in UTF-8. An empty string removes it.
    /// It replaces all the test files of the rule.
    #[serde(rename = "sample_file")]
    pub sample_file: Option<String>,
    /// The severity of the findings that the rule reports.
    /// - `critical`: The highest severity.
    /// - `high`: The second highest severity.
    /// - `medium`: The middle severity.
    /// - `low`: The second lowest severity.
    /// - `info`: The lowest severity, for informational findings.
    #[serde(rename = "severity")]
    pub severity: Option<crate::datadogV2::model::SecurityIaCCustomRuleSeverity>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleUpdateAttributes {
    pub fn new() -> SecurityIaCCustomRuleUpdateAttributes {
        SecurityIaCCustomRuleUpdateAttributes {
            category: None,
            cwe_id: None,
            description: None,
            is_published: None,
            name: None,
            platform: None,
            provider: None,
            rego_query: None,
            sample_file: None,
            severity: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn category(
        mut self,
        value: crate::datadogV2::model::SecurityIaCCustomRuleCategory,
    ) -> Self {
        self.category = Some(value);
        self
    }

    pub fn cwe_id(mut self, value: String) -> Self {
        self.cwe_id = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn is_published(mut self, value: bool) -> Self {
        self.is_published = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn platform(
        mut self,
        value: crate::datadogV2::model::SecurityIaCCustomRulePlatform,
    ) -> Self {
        self.platform = Some(value);
        self
    }

    pub fn provider(mut self, value: String) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn rego_query(mut self, value: String) -> Self {
        self.rego_query = Some(value);
        self
    }

    pub fn sample_file(mut self, value: String) -> Self {
        self.sample_file = Some(value);
        self
    }

    pub fn severity(
        mut self,
        value: crate::datadogV2::model::SecurityIaCCustomRuleSeverity,
    ) -> Self {
        self.severity = Some(value);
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

impl Default for SecurityIaCCustomRuleUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleUpdateAttributesVisitor {
            type Value = SecurityIaCCustomRuleUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<crate::datadogV2::model::SecurityIaCCustomRuleCategory> =
                    None;
                let mut cwe_id: Option<String> = None;
                let mut description: Option<String> = None;
                let mut is_published: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut platform: Option<crate::datadogV2::model::SecurityIaCCustomRulePlatform> =
                    None;
                let mut provider: Option<String> = None;
                let mut rego_query: Option<String> = None;
                let mut sample_file: Option<String> = None;
                let mut severity: Option<crate::datadogV2::model::SecurityIaCCustomRuleSeverity> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "category" => {
                            if v.is_null() {
                                continue;
                            }
                            category = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _category) = category {
                                match _category {
                                    crate::datadogV2::model::SecurityIaCCustomRuleCategory::UnparsedObject(_category) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "cwe_id" => {
                            if v.is_null() {
                                continue;
                            }
                            cwe_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_published" => {
                            if v.is_null() {
                                continue;
                            }
                            is_published =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "platform" => {
                            if v.is_null() {
                                continue;
                            }
                            platform = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _platform) = platform {
                                match _platform {
                                    crate::datadogV2::model::SecurityIaCCustomRulePlatform::UnparsedObject(_platform) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "provider" => {
                            if v.is_null() {
                                continue;
                            }
                            provider = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rego_query" => {
                            if v.is_null() {
                                continue;
                            }
                            rego_query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sample_file" => {
                            if v.is_null() {
                                continue;
                            }
                            sample_file =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "severity" => {
                            if v.is_null() {
                                continue;
                            }
                            severity = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _severity) = severity {
                                match _severity {
                                    crate::datadogV2::model::SecurityIaCCustomRuleSeverity::UnparsedObject(_severity) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = SecurityIaCCustomRuleUpdateAttributes {
                    category,
                    cwe_id,
                    description,
                    is_published,
                    name,
                    platform,
                    provider,
                    rego_query,
                    sample_file,
                    severity,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityIaCCustomRuleUpdateAttributesVisitor)
    }
}
