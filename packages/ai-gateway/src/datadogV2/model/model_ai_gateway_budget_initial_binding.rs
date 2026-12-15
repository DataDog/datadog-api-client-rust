// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Initial View or Edit grants for a budget or template.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayBudgetInitialBinding {
    /// Restriction policy principals receiving this access, formatted as `type:uuid`.
    /// Supported types are `user`, `team`, `role`, and `org`; `user` also accepts service account IDs.
    /// Principals must belong to the caller's organization and may appear only once across all bindings.
    /// The restriction-policy service validates principals and enforces the organization's total principal limit.
    #[serde(rename = "principals")]
    pub principals: Vec<String>,
    /// View or Edit access granted to restriction policy principals.
    #[serde(rename = "relation")]
    pub relation: crate::datadogV2::model::AiGatewayBudgetInitialRelation,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayBudgetInitialBinding {
    pub fn new(
        principals: Vec<String>,
        relation: crate::datadogV2::model::AiGatewayBudgetInitialRelation,
    ) -> AiGatewayBudgetInitialBinding {
        AiGatewayBudgetInitialBinding {
            principals,
            relation,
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

impl<'de> Deserialize<'de> for AiGatewayBudgetInitialBinding {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayBudgetInitialBindingVisitor;
        impl<'a> Visitor<'a> for AiGatewayBudgetInitialBindingVisitor {
            type Value = AiGatewayBudgetInitialBinding;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut principals: Option<Vec<String>> = None;
                let mut relation: Option<crate::datadogV2::model::AiGatewayBudgetInitialRelation> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "principals" => {
                            principals = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "relation" => {
                            relation = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _relation) = relation {
                                match _relation {
                                    crate::datadogV2::model::AiGatewayBudgetInitialRelation::UnparsedObject(_relation) => {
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
                let principals = principals.ok_or_else(|| M::Error::missing_field("principals"))?;
                let relation = relation.ok_or_else(|| M::Error::missing_field("relation"))?;

                let content = AiGatewayBudgetInitialBinding {
                    principals,
                    relation,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayBudgetInitialBindingVisitor)
    }
}
