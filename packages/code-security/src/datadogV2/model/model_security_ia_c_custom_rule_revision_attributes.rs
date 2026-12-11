// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The attributes of one revision of an IaC custom rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleRevisionAttributes {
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
    /// The creation time of the revision, in milliseconds since the Unix epoch, in UTC.
    #[serde(rename = "created_at")]
    pub created_at: i64,
    /// The UUID (universally unique identifier) of the user who stored the revision.
    #[serde(rename = "created_by_id")]
    pub created_by_id: String,
    /// The CWE (Common Weakness Enumeration) ID of the weakness that the rule detects, in the `CWE-<number>` format.
    /// `null` when the revision has no CWE ID.
    #[serialize_always]
    #[serde(rename = "cwe_id")]
    pub cwe_id: Option<String>,
    /// What the rule detects and why it matters.
    #[serde(rename = "description")]
    pub description: String,
    /// `true` when this revision published the rule, so that scans ran it.
    /// `false` when this revision kept the rule as a draft.
    #[serde(rename = "is_published")]
    pub is_published: bool,
    /// The display name of the rule.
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
    /// The cloud or service provider that the rule targets, in lowercase.
    /// `null` when the revision has no provider.
    #[serialize_always]
    #[serde(rename = "provider")]
    pub provider: Option<String>,
    /// The Rego source of the rule, in plain text.
    #[serde(rename = "rego_query")]
    pub rego_query: String,
    /// The ID of the rule that the revision belongs to.
    #[serde(rename = "rule_id")]
    pub rule_id: String,
    /// An example IaC file, in plain text, that contains the misconfiguration that the rule detects.
    /// `null` when the revision has no sample file.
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
    /// The number of the revision, starting at `1`.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleRevisionAttributes {
    pub fn new(
        category: crate::datadogV2::model::SecurityIaCCustomRuleCategory,
        created_at: i64,
        created_by_id: String,
        cwe_id: Option<String>,
        description: String,
        is_published: bool,
        name: String,
        platform: crate::datadogV2::model::SecurityIaCCustomRuleStoredPlatform,
        provider: Option<String>,
        rego_query: String,
        rule_id: String,
        sample_file: Option<String>,
        severity: crate::datadogV2::model::SecurityIaCCustomRuleSeverity,
        version: i64,
    ) -> SecurityIaCCustomRuleRevisionAttributes {
        SecurityIaCCustomRuleRevisionAttributes {
            category,
            created_at,
            created_by_id,
            cwe_id,
            description,
            is_published,
            name,
            platform,
            provider,
            rego_query,
            rule_id,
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleRevisionAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleRevisionAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleRevisionAttributesVisitor {
            type Value = SecurityIaCCustomRuleRevisionAttributes;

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
                let mut name: Option<String> = None;
                let mut platform: Option<
                    crate::datadogV2::model::SecurityIaCCustomRuleStoredPlatform,
                > = None;
                let mut provider: Option<Option<String>> = None;
                let mut rego_query: Option<String> = None;
                let mut rule_id: Option<String> = None;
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
                        "rule_id" => {
                            rule_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let platform = platform.ok_or_else(|| M::Error::missing_field("platform"))?;
                let provider = provider.ok_or_else(|| M::Error::missing_field("provider"))?;
                let rego_query = rego_query.ok_or_else(|| M::Error::missing_field("rego_query"))?;
                let rule_id = rule_id.ok_or_else(|| M::Error::missing_field("rule_id"))?;
                let sample_file =
                    sample_file.ok_or_else(|| M::Error::missing_field("sample_file"))?;
                let severity = severity.ok_or_else(|| M::Error::missing_field("severity"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityIaCCustomRuleRevisionAttributes {
                    category,
                    created_at,
                    created_by_id,
                    cwe_id,
                    description,
                    is_published,
                    name,
                    platform,
                    provider,
                    rego_query,
                    rule_id,
                    sample_file,
                    severity,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityIaCCustomRuleRevisionAttributesVisitor)
    }
}
