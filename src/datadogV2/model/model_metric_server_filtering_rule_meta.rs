// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Server filtering rule metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricServerFilteringRuleMeta {
    /// Where the rule is enforced: `agent` or `server`.
    #[serde(rename = "enforcement")]
    pub enforcement: String,
    /// Time the rule was last modified.
    #[serde(rename = "modified_at")]
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// Handle of the user who last modified the rule.
    #[serialize_always]
    #[serde(rename = "modified_by_handle")]
    pub modified_by_handle: Option<String>,
    /// Name of the filtering rule.
    #[serde(rename = "name")]
    pub name: String,
    /// Pagination information.
    #[serde(rename = "page")]
    pub page: crate::datadogV2::model::MetricFilteringPagination,
    /// Version of the filtering rule.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricServerFilteringRuleMeta {
    pub fn new(
        enforcement: String,
        modified_at: chrono::DateTime<chrono::Utc>,
        modified_by_handle: Option<String>,
        name: String,
        page: crate::datadogV2::model::MetricFilteringPagination,
        version: i64,
    ) -> MetricServerFilteringRuleMeta {
        MetricServerFilteringRuleMeta {
            enforcement,
            modified_at,
            modified_by_handle,
            name,
            page,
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

impl<'de> Deserialize<'de> for MetricServerFilteringRuleMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricServerFilteringRuleMetaVisitor;
        impl<'a> Visitor<'a> for MetricServerFilteringRuleMetaVisitor {
            type Value = MetricServerFilteringRuleMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut enforcement: Option<String> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut modified_by_handle: Option<Option<String>> = None;
                let mut name: Option<String> = None;
                let mut page: Option<crate::datadogV2::model::MetricFilteringPagination> = None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "enforcement" => {
                            enforcement =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_by_handle" => {
                            modified_by_handle =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "page" => {
                            page = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let enforcement =
                    enforcement.ok_or_else(|| M::Error::missing_field("enforcement"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let modified_by_handle = modified_by_handle
                    .ok_or_else(|| M::Error::missing_field("modified_by_handle"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let page = page.ok_or_else(|| M::Error::missing_field("page"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = MetricServerFilteringRuleMeta {
                    enforcement,
                    modified_at,
                    modified_by_handle,
                    name,
                    page,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricServerFilteringRuleMetaVisitor)
    }
}
