// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a feature flag in list responses.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FeatureFlagListItemAttributes {
    /// The timestamp when the feature flag was archived.
    #[serde(
        rename = "archived_at",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub archived_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// How subjects are assigned to variants. `DATADOG` is the native scheme. `EPPO` reproduces the assignments that Eppo made for a flag migrated from Eppo, so its subjects keep their variants. Set when the flag is created and never changed.
    #[serde(rename = "bucketing_mode")]
    pub bucketing_mode: Option<crate::datadogV2::model::FeatureFlagBucketingMode>,
    /// The timestamp when the feature flag was created.
    #[serde(rename = "created_at")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The ID of the user who created the feature flag.
    #[serde(rename = "created_by")]
    pub created_by: Option<uuid::Uuid>,
    /// The description of the feature flag.
    #[serde(rename = "description")]
    pub description: String,
    /// Distribution channel for the feature flag.
    #[serde(rename = "distribution_channel")]
    pub distribution_channel: Option<String>,
    /// Environment-specific settings for the feature flag.
    #[serde(rename = "feature_flag_environments")]
    pub feature_flag_environments:
        Option<Vec<crate::datadogV2::model::FeatureFlagEnvironmentListItem>>,
    /// Indicates whether the current user has marked the feature flag as a favorite.
    #[serde(rename = "is_favorite")]
    pub is_favorite: Option<bool>,
    /// JSON schema for validation when value_type is JSON.
    #[serde(
        rename = "json_schema",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub json_schema: Option<Option<String>>,
    /// The unique key of the feature flag.
    #[serde(rename = "key")]
    pub key: String,
    /// The ID of the user who last updated the feature flag.
    #[serde(rename = "last_updated_by")]
    pub last_updated_by: Option<uuid::Uuid>,
    /// The name of the feature flag.
    #[serde(rename = "name")]
    pub name: String,
    /// Indicates whether this feature flag requires approval for changes.
    #[serde(rename = "require_approval")]
    pub require_approval: Option<bool>,
    /// The feature flag's current staleness state and suggested actions.
    #[serde(rename = "staleness_details")]
    pub staleness_details: Option<crate::datadogV2::model::FeatureFlagStalenessDetails>,
    /// Legacy status retained for compatibility. This field is always `ACTIVE`; use
    /// `staleness_details.staleness_status` for the computed status. Do not copy it into an update
    /// request: sending `ACTIVE` makes a `PERMANENT` flag temporary and clears any snooze.
    #[deprecated]
    #[serde(rename = "staleness_status")]
    pub staleness_status: Option<String>,
    /// An explicit staleness status override. Omitted when no override is set.
    #[serde(rename = "staleness_status_override")]
    pub staleness_status_override:
        Option<crate::datadogV2::model::FeatureFlagStalenessStatusOverride>,
    /// Tags associated with the feature flag.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// Whether the flag is marked as managed by Terraform. The marker does not change permissions or approval requirements.
    #[serde(rename = "terraform_managed")]
    pub terraform_managed: Option<bool>,
    /// The timestamp when the feature flag was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The type of values for the feature flag variants.
    #[serde(rename = "value_type")]
    pub value_type: crate::datadogV2::model::ValueType,
    /// The variants of the feature flag.
    #[serde(rename = "variants")]
    pub variants: Vec<crate::datadogV2::model::Variant>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FeatureFlagListItemAttributes {
    pub fn new(
        description: String,
        key: String,
        name: String,
        value_type: crate::datadogV2::model::ValueType,
        variants: Vec<crate::datadogV2::model::Variant>,
    ) -> FeatureFlagListItemAttributes {
        #[allow(deprecated)]
        FeatureFlagListItemAttributes {
            archived_at: None,
            bucketing_mode: None,
            created_at: None,
            created_by: None,
            description,
            distribution_channel: None,
            feature_flag_environments: None,
            is_favorite: None,
            json_schema: None,
            key,
            last_updated_by: None,
            name,
            require_approval: None,
            staleness_details: None,
            staleness_status: None,
            staleness_status_override: None,
            tags: None,
            terraform_managed: None,
            updated_at: None,
            value_type,
            variants,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn archived_at(mut self, value: Option<chrono::DateTime<chrono::Utc>>) -> Self {
        self.archived_at = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn bucketing_mode(
        mut self,
        value: crate::datadogV2::model::FeatureFlagBucketingMode,
    ) -> Self {
        self.bucketing_mode = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn created_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn created_by(mut self, value: uuid::Uuid) -> Self {
        self.created_by = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn distribution_channel(mut self, value: String) -> Self {
        self.distribution_channel = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn feature_flag_environments(
        mut self,
        value: Vec<crate::datadogV2::model::FeatureFlagEnvironmentListItem>,
    ) -> Self {
        self.feature_flag_environments = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn is_favorite(mut self, value: bool) -> Self {
        self.is_favorite = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn json_schema(mut self, value: Option<String>) -> Self {
        self.json_schema = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn last_updated_by(mut self, value: uuid::Uuid) -> Self {
        self.last_updated_by = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn require_approval(mut self, value: bool) -> Self {
        self.require_approval = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn staleness_details(
        mut self,
        value: crate::datadogV2::model::FeatureFlagStalenessDetails,
    ) -> Self {
        self.staleness_details = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn staleness_status(mut self, value: String) -> Self {
        self.staleness_status = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn staleness_status_override(
        mut self,
        value: crate::datadogV2::model::FeatureFlagStalenessStatusOverride,
    ) -> Self {
        self.staleness_status_override = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn terraform_managed(mut self, value: bool) -> Self {
        self.terraform_managed = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn updated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.updated_at = Some(value);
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

impl<'de> Deserialize<'de> for FeatureFlagListItemAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FeatureFlagListItemAttributesVisitor;
        impl<'a> Visitor<'a> for FeatureFlagListItemAttributesVisitor {
            type Value = FeatureFlagListItemAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut archived_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut bucketing_mode: Option<crate::datadogV2::model::FeatureFlagBucketingMode> =
                    None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<uuid::Uuid> = None;
                let mut description: Option<String> = None;
                let mut distribution_channel: Option<String> = None;
                let mut feature_flag_environments: Option<
                    Vec<crate::datadogV2::model::FeatureFlagEnvironmentListItem>,
                > = None;
                let mut is_favorite: Option<bool> = None;
                let mut json_schema: Option<Option<String>> = None;
                let mut key: Option<String> = None;
                let mut last_updated_by: Option<uuid::Uuid> = None;
                let mut name: Option<String> = None;
                let mut require_approval: Option<bool> = None;
                let mut staleness_details: Option<
                    crate::datadogV2::model::FeatureFlagStalenessDetails,
                > = None;
                let mut staleness_status: Option<String> = None;
                let mut staleness_status_override: Option<
                    crate::datadogV2::model::FeatureFlagStalenessStatusOverride,
                > = None;
                let mut tags: Option<Vec<String>> = None;
                let mut terraform_managed: Option<bool> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut value_type: Option<crate::datadogV2::model::ValueType> = None;
                let mut variants: Option<Vec<crate::datadogV2::model::Variant>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "archived_at" => {
                            archived_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "bucketing_mode" => {
                            if v.is_null() {
                                continue;
                            }
                            bucketing_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _bucketing_mode) = bucketing_mode {
                                match _bucketing_mode {
                                    crate::datadogV2::model::FeatureFlagBucketingMode::UnparsedObject(_bucketing_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "created_at" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            if v.is_null() {
                                continue;
                            }
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "distribution_channel" => {
                            if v.is_null() {
                                continue;
                            }
                            distribution_channel =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "feature_flag_environments" => {
                            if v.is_null() {
                                continue;
                            }
                            feature_flag_environments =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_favorite" => {
                            if v.is_null() {
                                continue;
                            }
                            is_favorite =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "json_schema" => {
                            json_schema =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "key" => {
                            key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_updated_by" => {
                            if v.is_null() {
                                continue;
                            }
                            last_updated_by =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "require_approval" => {
                            if v.is_null() {
                                continue;
                            }
                            require_approval =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "staleness_details" => {
                            if v.is_null() {
                                continue;
                            }
                            staleness_details =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "staleness_status" => {
                            if v.is_null() {
                                continue;
                            }
                            staleness_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "staleness_status_override" => {
                            if v.is_null() {
                                continue;
                            }
                            staleness_status_override =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _staleness_status_override) = staleness_status_override
                            {
                                match _staleness_status_override {
                                    crate::datadogV2::model::FeatureFlagStalenessStatusOverride::UnparsedObject(_staleness_status_override) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "terraform_managed" => {
                            if v.is_null() {
                                continue;
                            }
                            terraform_managed =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value_type" => {
                            value_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _value_type) = value_type {
                                match _value_type {
                                    crate::datadogV2::model::ValueType::UnparsedObject(
                                        _value_type,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "variants" => {
                            variants = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let key = key.ok_or_else(|| M::Error::missing_field("key"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let value_type = value_type.ok_or_else(|| M::Error::missing_field("value_type"))?;
                let variants = variants.ok_or_else(|| M::Error::missing_field("variants"))?;

                #[allow(deprecated)]
                let content = FeatureFlagListItemAttributes {
                    archived_at,
                    bucketing_mode,
                    created_at,
                    created_by,
                    description,
                    distribution_channel,
                    feature_flag_environments,
                    is_favorite,
                    json_schema,
                    key,
                    last_updated_by,
                    name,
                    require_approval,
                    staleness_details,
                    staleness_status,
                    staleness_status_override,
                    tags,
                    terraform_managed,
                    updated_at,
                    value_type,
                    variants,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FeatureFlagListItemAttributesVisitor)
    }
}
