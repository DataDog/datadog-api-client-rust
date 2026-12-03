// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of the IaC custom rule to create.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleCreateAttributes {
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
    pub category: crate::datadogV2::model::SecurityIaCCustomRuleCategory,
    /// The CWE (Common Weakness Enumeration) ID of the weakness that the rule detects, in the `CWE-<number>` format.
    #[serde(rename = "cwe_id")]
    pub cwe_id: Option<String>,
    /// What the rule detects and why it matters, at most 10,000 bytes in UTF-8. Defaults to an empty string.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// The display name of the rule, between 1 and 60 bytes in UTF-8.
    #[serde(rename = "name")]
    pub name: String,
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
    pub platform: crate::datadogV2::model::SecurityIaCCustomRulePlatform,
    /// The cloud or service provider that the rule targets, at most 64 bytes in UTF-8, for example `aws`. The API stores it in lowercase.
    #[serde(rename = "provider")]
    pub provider: Option<String>,
    /// The Rego source of the rule, in plain text, at most 75,000 bytes in UTF-8.
    /// The rule runs only if it declares `package datadog`.
    /// Check it with `POST /api/v2/security/code_security/iac_custom_rules/validate` first.
    #[serde(rename = "rego_query")]
    pub rego_query: String,
    /// An example IaC file, in plain text, that contains the misconfiguration that the rule detects, at most 75,000 bytes in UTF-8.
    #[serde(rename = "sample_file")]
    pub sample_file: Option<String>,
    /// The severity of the findings that the rule reports.
    /// - `critical`: The highest severity.
    /// - `high`: The second highest severity.
    /// - `medium`: The middle severity.
    /// - `low`: The second lowest severity.
    /// - `info`: The lowest severity, for informational findings.
    #[serde(rename = "severity")]
    pub severity: crate::datadogV2::model::SecurityIaCCustomRuleSeverity,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleCreateAttributes {
    pub fn new(
        category: crate::datadogV2::model::SecurityIaCCustomRuleCategory,
        name: String,
        platform: crate::datadogV2::model::SecurityIaCCustomRulePlatform,
        rego_query: String,
        severity: crate::datadogV2::model::SecurityIaCCustomRuleSeverity,
    ) -> SecurityIaCCustomRuleCreateAttributes {
        SecurityIaCCustomRuleCreateAttributes {
            category,
            cwe_id: None,
            description: None,
            name,
            platform,
            provider: None,
            rego_query,
            sample_file: None,
            severity,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn cwe_id(mut self, value: String) -> Self {
        self.cwe_id = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn provider(mut self, value: String) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn sample_file(mut self, value: String) -> Self {
        self.sample_file = Some(value);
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleCreateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleCreateAttributesVisitor {
            type Value = SecurityIaCCustomRuleCreateAttributes;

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
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "platform" => {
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
                let category = category.ok_or_else(|| M::Error::missing_field("category"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let platform = platform.ok_or_else(|| M::Error::missing_field("platform"))?;
                let rego_query = rego_query.ok_or_else(|| M::Error::missing_field("rego_query"))?;
                let severity = severity.ok_or_else(|| M::Error::missing_field("severity"))?;

                let content = SecurityIaCCustomRuleCreateAttributes {
                    category,
                    cwe_id,
                    description,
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

        deserializer.deserialize_any(SecurityIaCCustomRuleCreateAttributesVisitor)
    }
}
