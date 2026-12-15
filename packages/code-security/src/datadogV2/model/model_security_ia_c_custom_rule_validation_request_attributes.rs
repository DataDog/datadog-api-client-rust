// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The rule to validate.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleValidationRequestAttributes {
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
    /// The Rego source of the rule, in plain text, at most 75,000 bytes in UTF-8.
    #[serde(rename = "rego_query")]
    pub rego_query: String,
    /// An IaC file to run the rule on, in plain text, at most 75,000 bytes in UTF-8. Omit it to only compile the rule.
    #[serde(rename = "sample_file")]
    pub sample_file: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleValidationRequestAttributes {
    pub fn new(
        platform: crate::datadogV2::model::SecurityIaCCustomRulePlatform,
        rego_query: String,
    ) -> SecurityIaCCustomRuleValidationRequestAttributes {
        SecurityIaCCustomRuleValidationRequestAttributes {
            platform,
            rego_query,
            sample_file: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleValidationRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleValidationRequestAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleValidationRequestAttributesVisitor {
            type Value = SecurityIaCCustomRuleValidationRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut platform: Option<crate::datadogV2::model::SecurityIaCCustomRulePlatform> =
                    None;
                let mut rego_query: Option<String> = None;
                let mut sample_file: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let platform = platform.ok_or_else(|| M::Error::missing_field("platform"))?;
                let rego_query = rego_query.ok_or_else(|| M::Error::missing_field("rego_query"))?;

                let content = SecurityIaCCustomRuleValidationRequestAttributes {
                    platform,
                    rego_query,
                    sample_file,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityIaCCustomRuleValidationRequestAttributesVisitor)
    }
}
