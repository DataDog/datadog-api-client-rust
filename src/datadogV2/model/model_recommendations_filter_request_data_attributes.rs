// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes used to filter and sort cost recommendations.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsFilterRequestDataAttributes {
    /// Additional fields to return from the recommendation event's custom attributes, selected
    /// by dotted paths such as `tags.env` or wildcard patterns such as `*target*`.
    /// Arrays are traversed without indexes. Matched objects and arrays are returned whole.
    /// A maximum of 256 selectors can be requested. Selectors that match nothing return no field.
    /// Deprecated: use `projection`, which keeps the structure of the selected fields.
    /// A request can't have both `extra_fields` and `projection`.
    #[deprecated]
    #[serde(rename = "extra_fields")]
    pub extra_fields: Option<Vec<String>>,
    /// Filter expression applied to the recommendations. When supplied, this attribute overrides
    /// `data.id`, including when empty. When omitted, `data.id` is used. If the resulting filter
    /// is empty, it defaults to `*`. Scope, view, and pagination still apply.
    #[serde(rename = "filter")]
    pub filter: Option<String>,
    /// Start of the time range to read, inclusive. Accepts an ISO 8601 date and time (for example,
    /// `2026-11-30T12:00:00Z`; a time without an offset is UTC), a date (`2026-11-30`, read as 00:00 UTC),
    /// a Unix timestamp, or date math. A number is a Unix timestamp in seconds when that is at most
    /// 10 years after the current time, and in milliseconds otherwise. Date math starts from `now`, or
    /// from a timestamp followed by `||` (for example, `2026-11-30||+12h`), and applies any number of
    /// `+` or `-` steps (for example, `now-7d`) and `/` rounding steps (for example, `now/d`), with the
    /// units `y`, `M`, `w`, `d`, `h` or `H` (hours), `m`, `s`, and `ms`. A step number is at most
    /// 2147483647, and smaller limits apply to some units. Rounding moves `from` back to the start of
    /// the unit. Times are resolved to the millisecond: a fractional time rounds up to the next
    /// millisecond, and `meta.window` shows the rounded range read. Times before 1970 or after 9999
    /// are rejected. Defaults to 1 day before `to`. A 1-day range holds exactly one generation, so
    /// leave out both `from` and `to` to read the current recommendations.
    #[serde(rename = "from")]
    pub from: Option<String>,
    /// Parts of each recommendation event to return in the `custom` and `tag` attributes. `@a.b` selects
    /// the attribute `a.b`, returned in `custom.a.b`; a bare `a` selects the tag `a`, returned in `tag.a`.
    /// A `*` matches any characters within one path segment or tag key, for example `@actions.*_state`.
    /// Selected parts keep the event's structure and JSON types: arrays stay arrays, with only the
    /// selected fields in each element, and a path that ends on an object returns the whole object.
    /// The other attributes are still returned. A maximum of 256 paths can be requested. A request
    /// can't have both `projection` and `extra_fields`.
    ///
    /// The default paths `@code_location.file_path`, `@actions.recommender.id`,
    /// `@actions.ccm_work_item.id`, `@actions.ccm_work_item.key`, and `@actions.ccm_work_item.status`
    /// are always added to the request's paths, so each result shows the file that defines the
    /// resource, when known, and its actions' Cloud Cost Management work items. Add paths for more
    /// fields, for example `@code_location.*`, `@actions.ccm_work_item.updated_at`, or
    /// `@actions.ccm_work_item.*`. An action without a work item still returns its
    /// `recommender.id`, so the actions stay aligned with the event's `actions`.
    #[serde(rename = "projection")]
    pub projection: Option<Vec<String>>,
    /// Recommendations scope. Defaults to `ccm`; use `experiment` for experimental recommendations
    /// or `*` for both. An empty value is treated as `ccm`.
    #[serde(rename = "scope")]
    pub scope: Option<crate::datadogV2::model::RecommendationsFilterRequestScope>,
    /// Ordered list of sort clauses applied to the result set.
    #[serde(rename = "sort")]
    pub sort: Option<Vec<crate::datadogV2::model::RecommendationsFilterRequestSortItems>>,
    /// End of the time range to read, exclusive, in the same formats as `from`. Rounding moves `to`
    /// forward to the end of the unit. Defaults to now. `from` must be before `to`. A range that holds
    /// no whole millisecond or no generation returns no recommendations.
    #[serde(rename = "to")]
    pub to: Option<String>,
    /// Status view to return: `all`, `active` (not dismissed), `dismissed`, `open`, `in-progress`,
    /// or `completed`. Defaults to `all`, which returns recommendations in every status.
    /// Unless the time range holds only the latest generation, rows match on their stored status.
    #[serde(rename = "view")]
    pub view: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsFilterRequestDataAttributes {
    pub fn new() -> RecommendationsFilterRequestDataAttributes {
        #[allow(deprecated)]
        RecommendationsFilterRequestDataAttributes {
            extra_fields: None,
            filter: None,
            from: None,
            projection: None,
            scope: None,
            sort: None,
            to: None,
            view: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn extra_fields(mut self, value: Vec<String>) -> Self {
        self.extra_fields = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn filter(mut self, value: String) -> Self {
        self.filter = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn from(mut self, value: String) -> Self {
        self.from = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn projection(mut self, value: Vec<String>) -> Self {
        self.projection = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn scope(
        mut self,
        value: crate::datadogV2::model::RecommendationsFilterRequestScope,
    ) -> Self {
        self.scope = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn sort(
        mut self,
        value: Vec<crate::datadogV2::model::RecommendationsFilterRequestSortItems>,
    ) -> Self {
        self.sort = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn to(mut self, value: String) -> Self {
        self.to = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn view(mut self, value: String) -> Self {
        self.view = Some(value);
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

impl Default for RecommendationsFilterRequestDataAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for RecommendationsFilterRequestDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsFilterRequestDataAttributesVisitor;
        impl<'a> Visitor<'a> for RecommendationsFilterRequestDataAttributesVisitor {
            type Value = RecommendationsFilterRequestDataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut extra_fields: Option<Vec<String>> = None;
                let mut filter: Option<String> = None;
                let mut from: Option<String> = None;
                let mut projection: Option<Vec<String>> = None;
                let mut scope: Option<crate::datadogV2::model::RecommendationsFilterRequestScope> =
                    None;
                let mut sort: Option<
                    Vec<crate::datadogV2::model::RecommendationsFilterRequestSortItems>,
                > = None;
                let mut to: Option<String> = None;
                let mut view: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "extra_fields" => {
                            if v.is_null() {
                                continue;
                            }
                            extra_fields =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filter" => {
                            if v.is_null() {
                                continue;
                            }
                            filter = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "from" => {
                            if v.is_null() {
                                continue;
                            }
                            from = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "projection" => {
                            if v.is_null() {
                                continue;
                            }
                            projection = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope" => {
                            if v.is_null() {
                                continue;
                            }
                            scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _scope) = scope {
                                match _scope {
                                    crate::datadogV2::model::RecommendationsFilterRequestScope::UnparsedObject(_scope) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "sort" => {
                            if v.is_null() {
                                continue;
                            }
                            sort = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "to" => {
                            if v.is_null() {
                                continue;
                            }
                            to = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "view" => {
                            if v.is_null() {
                                continue;
                            }
                            view = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                #[allow(deprecated)]
                let content = RecommendationsFilterRequestDataAttributes {
                    extra_fields,
                    filter,
                    from,
                    projection,
                    scope,
                    sort,
                    to,
                    view,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RecommendationsFilterRequestDataAttributesVisitor)
    }
}
