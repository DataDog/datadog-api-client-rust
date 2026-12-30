// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Scorecard rules response.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ListRulesResponse {
    /// Array of rule details.
    #[serde(rename = "data")]
    pub data: Option<Vec<crate::datadogV2::model::ListRulesResponseDataItem>>,
    /// Resources related to the returned rules. On create and update, it holds the rule's `policy_scope` when the rule has one; a `ddsql` rule saved without a scope has none.
    /// On list, it holds the resources requested with `include`.
    #[serde(rename = "included")]
    pub included: Option<Vec<crate::datadogV2::model::RuleResponseIncludedItem>>,
    /// Links attributes.
    #[serde(rename = "links")]
    pub links: Option<crate::datadogV2::model::ListRulesResponseLinks>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ListRulesResponse {
    pub fn new() -> ListRulesResponse {
        ListRulesResponse {
            data: None,
            included: None,
            links: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn data(mut self, value: Vec<crate::datadogV2::model::ListRulesResponseDataItem>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn included(
        mut self,
        value: Vec<crate::datadogV2::model::RuleResponseIncludedItem>,
    ) -> Self {
        self.included = Some(value);
        self
    }

    pub fn links(mut self, value: crate::datadogV2::model::ListRulesResponseLinks) -> Self {
        self.links = Some(value);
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

impl Default for ListRulesResponse {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ListRulesResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ListRulesResponseVisitor;
        impl<'a> Visitor<'a> for ListRulesResponseVisitor {
            type Value = ListRulesResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data: Option<Vec<crate::datadogV2::model::ListRulesResponseDataItem>> =
                    None;
                let mut included: Option<Vec<crate::datadogV2::model::RuleResponseIncludedItem>> =
                    None;
                let mut links: Option<crate::datadogV2::model::ListRulesResponseLinks> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data" => {
                            if v.is_null() {
                                continue;
                            }
                            data = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "included" => {
                            if v.is_null() {
                                continue;
                            }
                            included = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "links" => {
                            if v.is_null() {
                                continue;
                            }
                            links = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ListRulesResponse {
                    data,
                    included,
                    links,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ListRulesResponseVisitor)
    }
}
