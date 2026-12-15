// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Direct and inherited members of the requested team.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TeamHierarchyMembersResponse {
    /// Membership relationships for users who belong to the requested team or inherit membership through its descendant teams. Each user appears once, even if they belong to multiple teams in the hierarchy. Each relationship identifies the user and requested team, and indicates whether the user is a direct member of the requested team.
    #[serde(rename = "data")]
    pub data: Vec<crate::datadogV2::model::TeamHierarchyMember>,
    /// Requested users and the requested team. The team is included at most once, and descendant teams are not included. May be absent when the result is empty, even if requested.
    #[serde(rename = "included")]
    pub included: Option<Vec<crate::datadogV2::model::TeamHierarchyMemberIncluded>>,
    /// Page navigation links. Unavailable links are omitted.
    #[serde(rename = "links")]
    pub links: crate::datadogV2::model::TeamHierarchyMembersResponseLinks,
    /// Pagination metadata for the filtered members.
    #[serde(rename = "meta")]
    pub meta: crate::datadogV2::model::TeamHierarchyMembersResponseMeta,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TeamHierarchyMembersResponse {
    pub fn new(
        data: Vec<crate::datadogV2::model::TeamHierarchyMember>,
        links: crate::datadogV2::model::TeamHierarchyMembersResponseLinks,
        meta: crate::datadogV2::model::TeamHierarchyMembersResponseMeta,
    ) -> TeamHierarchyMembersResponse {
        TeamHierarchyMembersResponse {
            data,
            included: None,
            links,
            meta,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn included(
        mut self,
        value: Vec<crate::datadogV2::model::TeamHierarchyMemberIncluded>,
    ) -> Self {
        self.included = Some(value);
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

impl<'de> Deserialize<'de> for TeamHierarchyMembersResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TeamHierarchyMembersResponseVisitor;
        impl<'a> Visitor<'a> for TeamHierarchyMembersResponseVisitor {
            type Value = TeamHierarchyMembersResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data: Option<Vec<crate::datadogV2::model::TeamHierarchyMember>> = None;
                let mut included: Option<
                    Vec<crate::datadogV2::model::TeamHierarchyMemberIncluded>,
                > = None;
                let mut links: Option<crate::datadogV2::model::TeamHierarchyMembersResponseLinks> =
                    None;
                let mut meta: Option<crate::datadogV2::model::TeamHierarchyMembersResponseMeta> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data" => {
                            data = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "included" => {
                            if v.is_null() {
                                continue;
                            }
                            included = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "links" => {
                            links = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "meta" => {
                            meta = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let data = data.ok_or_else(|| M::Error::missing_field("data"))?;
                let links = links.ok_or_else(|| M::Error::missing_field("links"))?;
                let meta = meta.ok_or_else(|| M::Error::missing_field("meta"))?;

                let content = TeamHierarchyMembersResponse {
                    data,
                    included,
                    links,
                    meta,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TeamHierarchyMembersResponseVisitor)
    }
}
