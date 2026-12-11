// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of an IaC custom rule, from its current revision.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleAttributes {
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
    /// The creation time of the rule, in milliseconds since the Unix epoch, in UTC.
    #[serde(rename = "created_at")]
    pub created_at: i64,
    /// The UUID (universally unique identifier) of the user who created the rule.
    #[serde(rename = "created_by_id")]
    pub created_by_id: String,
    /// The CWE (Common Weakness Enumeration) ID of the weakness that the rule detects, in the `CWE-<number>` format.
    /// `null` when the rule has no CWE ID.
    #[serialize_always]
    #[serde(rename = "cwe_id")]
    pub cwe_id: Option<String>,
    /// What the rule detects and why it matters, at most 10,000 bytes in UTF-8.
    /// Search it with `filter[query]`.
    #[serde(rename = "description")]
    pub description: String,
    /// `true` when scans run the rule.
    /// `false` when the rule is a draft, which scans skip.
    /// Filter with `filter[is_published]=true`.
    #[serde(rename = "is_published")]
    pub is_published: bool,
    /// The creation time of the current revision, in milliseconds since the Unix epoch, in UTC.
    #[serde(rename = "modified_at")]
    pub modified_at: i64,
    /// The UUID of the user who stored the current revision.
    #[serde(rename = "modified_by_id")]
    pub modified_by_id: String,
    /// The display name of the rule, between 1 and 60 bytes in UTF-8.
    /// Search it with `filter[query]`.
    #[serde(rename = "name")]
    pub name: String,
    /// The IaC (Infrastructure as Code) platform of the files that the rule scans, as stored.
    /// Rules created outside this API can have a platform that custom rules don't support.
    /// Scans don't run these rules, and create, update, and validate requests don't accept that platform.
    /// - `ansible`: Ansible playbooks.
    /// - `azure_resource_manager`: Azure Resource Manager templates. Custom rules don't support it.
    /// - `buildah`: Buildah files. Custom rules don't support it.
    /// - `cicd`: GitHub Actions workflows.
    /// - `cloudformation`: AWS CloudFormation templates.
    /// - `common`: Rules that aren't specific to one platform. Custom rules don't support it.
    /// - `crossplane`: Crossplane manifests. Custom rules don't support it.
    /// - `docker_compose`: Docker Compose files.
    /// - `dockerfile`: Dockerfiles.
    /// - `google_deployment_manager`: Google Cloud Deployment Manager templates. Custom rules don't support it.
    /// - `grpc`: gRPC Protocol Buffers definitions. Custom rules don't support it.
    /// - `knative`: Knative manifests. Custom rules don't support it.
    /// - `kubernetes`: Kubernetes manifests.
    /// - `openapi`: OpenAPI definitions. Custom rules don't support it.
    /// - `pulumi`: Pulumi programs. Custom rules don't support it.
    /// - `serverless_fw`: Serverless Framework files. Custom rules don't support it.
    /// - `terraform`: Terraform configuration files.
    #[serde(rename = "platform")]
    pub platform: crate::datadogV2::model::SecurityIaCCustomRuleStoredPlatform,
    /// The cloud or service provider that the rule targets, in lowercase, for example `aws`.
    /// `null` when the rule has no provider.
    /// Filter with `filter[provider]=aws`.
    #[serialize_always]
    #[serde(rename = "provider")]
    pub provider: Option<String>,
    /// The Rego source of the rule, in plain text.
    #[serde(rename = "rego_query")]
    pub rego_query: String,
    /// An example IaC file, in plain text, that contains the misconfiguration that the rule detects.
    /// `null` when the rule has no sample file.
    #[serialize_always]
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
    /// The number of the current revision, starting at `1`.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleAttributes {
    pub fn new(
        category: crate::datadogV2::model::SecurityIaCCustomRuleCategory,
        created_at: i64,
        created_by_id: String,
        cwe_id: Option<String>,
        description: String,
        is_published: bool,
        modified_at: i64,
        modified_by_id: String,
        name: String,
        platform: crate::datadogV2::model::SecurityIaCCustomRuleStoredPlatform,
        provider: Option<String>,
        rego_query: String,
        sample_file: Option<String>,
        severity: crate::datadogV2::model::SecurityIaCCustomRuleSeverity,
        version: i64,
    ) -> SecurityIaCCustomRuleAttributes {
        SecurityIaCCustomRuleAttributes {
            category,
            created_at,
            created_by_id,
            cwe_id,
            description,
            is_published,
            modified_at,
            modified_by_id,
            name,
            platform,
            provider,
            rego_query,
            sample_file,
            severity,
            version,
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleAttributesVisitor {
            type Value = SecurityIaCCustomRuleAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<crate::datadogV2::model::SecurityIaCCustomRuleCategory> =
                    None;
                let mut created_at: Option<i64> = None;
                let mut created_by_id: Option<String> = None;
                let mut cwe_id: Option<Option<String>> = None;
                let mut description: Option<String> = None;
                let mut is_published: Option<bool> = None;
                let mut modified_at: Option<i64> = None;
                let mut modified_by_id: Option<String> = None;
                let mut name: Option<String> = None;
                let mut platform: Option<
                    crate::datadogV2::model::SecurityIaCCustomRuleStoredPlatform,
                > = None;
                let mut provider: Option<Option<String>> = None;
                let mut rego_query: Option<String> = None;
                let mut sample_file: Option<Option<String>> = None;
                let mut severity: Option<crate::datadogV2::model::SecurityIaCCustomRuleSeverity> =
                    None;
                let mut version: Option<i64> = None;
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
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by_id" => {
                            created_by_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cwe_id" => {
                            cwe_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_published" => {
                            is_published =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_by_id" => {
                            modified_by_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "platform" => {
                            platform = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _platform) = platform {
                                match _platform {
                                    crate::datadogV2::model::SecurityIaCCustomRuleStoredPlatform::UnparsedObject(_platform) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "provider" => {
                            provider = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rego_query" => {
                            rego_query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sample_file" => {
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
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let category = category.ok_or_else(|| M::Error::missing_field("category"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_by_id =
                    created_by_id.ok_or_else(|| M::Error::missing_field("created_by_id"))?;
                let cwe_id = cwe_id.ok_or_else(|| M::Error::missing_field("cwe_id"))?;
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let is_published =
                    is_published.ok_or_else(|| M::Error::missing_field("is_published"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let modified_by_id =
                    modified_by_id.ok_or_else(|| M::Error::missing_field("modified_by_id"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let platform = platform.ok_or_else(|| M::Error::missing_field("platform"))?;
                let provider = provider.ok_or_else(|| M::Error::missing_field("provider"))?;
                let rego_query = rego_query.ok_or_else(|| M::Error::missing_field("rego_query"))?;
                let sample_file =
                    sample_file.ok_or_else(|| M::Error::missing_field("sample_file"))?;
                let severity = severity.ok_or_else(|| M::Error::missing_field("severity"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityIaCCustomRuleAttributes {
                    category,
                    created_at,
                    created_by_id,
                    cwe_id,
                    description,
                    is_published,
                    modified_at,
                    modified_by_id,
                    name,
                    platform,
                    provider,
                    rego_query,
                    sample_file,
                    severity,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityIaCCustomRuleAttributesVisitor)
    }
}
