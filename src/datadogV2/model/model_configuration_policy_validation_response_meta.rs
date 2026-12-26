// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Suggested configuration policies the change would break. These warn but don't block.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfigurationPolicyValidationResponseMeta {
    /// Configuration policies with `enforced: false` that the change would break.
    #[serde(rename = "unenforced_policies")]
    pub unenforced_policies: Vec<crate::datadogV2::model::ConfigurationPolicyData>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ConfigurationPolicyValidationResponseMeta {
    pub fn new(
        unenforced_policies: Vec<crate::datadogV2::model::ConfigurationPolicyData>,
    ) -> ConfigurationPolicyValidationResponseMeta {
        ConfigurationPolicyValidationResponseMeta {
            unenforced_policies,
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

impl<'de> Deserialize<'de> for ConfigurationPolicyValidationResponseMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ConfigurationPolicyValidationResponseMetaVisitor;
        impl<'a> Visitor<'a> for ConfigurationPolicyValidationResponseMetaVisitor {
            type Value = ConfigurationPolicyValidationResponseMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut unenforced_policies: Option<
                    Vec<crate::datadogV2::model::ConfigurationPolicyData>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "unenforced_policies" => {
                            unenforced_policies =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let unenforced_policies = unenforced_policies
                    .ok_or_else(|| M::Error::missing_field("unenforced_policies"))?;

                let content = ConfigurationPolicyValidationResponseMeta {
                    unenforced_policies,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ConfigurationPolicyValidationResponseMetaVisitor)
    }
}
