// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The fields of the saved filter to create.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreateSavedFilterAttributes {
    /// How the saved filter was authored. RULES indicates rule-based authoring and LIST indicates list import. Both types return targeting rules and conditions.
    #[serde(rename = "creation_type")]
    pub creation_type: Option<crate::datadogV2::model::SavedFilterCreationType>,
    /// An optional description of the saved filter.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Optional JSON metadata recording where a saved filter came from. Returned by both the create and list operations, which lets a migration tool match stored filters against its source system and skip the ones it has already imported. The serialized value must not exceed 4096 bytes.
    #[serde(rename = "migration_metadata")]
    pub migration_metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// The name of the saved filter. Must be unique within the organization. A name that is already in use returns a 409 response.
    #[serde(rename = "name")]
    pub name: String,
    /// Targeting rules combined with OR. Conditions within each rule are combined with AND. Must contain at least one rule. Saved filters cannot reference other saved filters, so a condition that carries a saved filter reference returns a 400 response. Feature flag allocations and experiment protocol targeting rules can both reference a saved filter.
    #[serde(rename = "targeting_rules")]
    pub targeting_rules: Vec<crate::datadogV2::model::SavedFilterTargetingRuleRequest>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CreateSavedFilterAttributes {
    pub fn new(
        name: String,
        targeting_rules: Vec<crate::datadogV2::model::SavedFilterTargetingRuleRequest>,
    ) -> CreateSavedFilterAttributes {
        CreateSavedFilterAttributes {
            creation_type: None,
            description: None,
            migration_metadata: None,
            name,
            targeting_rules,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn creation_type(
        mut self,
        value: crate::datadogV2::model::SavedFilterCreationType,
    ) -> Self {
        self.creation_type = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn migration_metadata(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.migration_metadata = Some(value);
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

impl<'de> Deserialize<'de> for CreateSavedFilterAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CreateSavedFilterAttributesVisitor;
        impl<'a> Visitor<'a> for CreateSavedFilterAttributesVisitor {
            type Value = CreateSavedFilterAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut creation_type: Option<crate::datadogV2::model::SavedFilterCreationType> =
                    None;
                let mut description: Option<String> = None;
                let mut migration_metadata: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut name: Option<String> = None;
                let mut targeting_rules: Option<
                    Vec<crate::datadogV2::model::SavedFilterTargetingRuleRequest>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "creation_type" => {
                            if v.is_null() {
                                continue;
                            }
                            creation_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _creation_type) = creation_type {
                                match _creation_type {
                                    crate::datadogV2::model::SavedFilterCreationType::UnparsedObject(_creation_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "migration_metadata" => {
                            if v.is_null() {
                                continue;
                            }
                            migration_metadata =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "targeting_rules" => {
                            targeting_rules =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let targeting_rules =
                    targeting_rules.ok_or_else(|| M::Error::missing_field("targeting_rules"))?;

                let content = CreateSavedFilterAttributes {
                    creation_type,
                    description,
                    migration_metadata,
                    name,
                    targeting_rules,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CreateSavedFilterAttributesVisitor)
    }
}
