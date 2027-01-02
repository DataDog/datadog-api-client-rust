// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The treemap visualization enables you to display hierarchical and nested data. It is well suited for queries that describe part-whole relationships, such as resource usage by availability zone, data center, or team.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TreeMapWidgetDefinition {
    /// Tree Map Widget Definition Color By.
    #[serde(rename = "color_by")]
    pub color_by: Option<crate::datadogV1_20270101::model::TreeMapWidgetDefinitionColorBy>,
    /// List of custom links.
    #[serde(rename = "custom_links")]
    pub custom_links: Option<Vec<crate::datadogV1_20270101::model::WidgetCustomLink>>,
    /// The description of the widget.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Grouping for process-memory treemaps: `process`, `user`, or `family`.
    #[serde(rename = "group_by")]
    pub group_by: Option<crate::datadogV1_20270101::model::TreeMapWidgetDefinitionGroupBy>,
    /// Optional free-form notes associated with the widget.
    #[serde(rename = "notes")]
    pub notes: Option<String>,
    /// List of widget requests.
    #[serde(rename = "requests")]
    pub requests: Vec<crate::datadogV1_20270101::model::TreemapBackendRequest>,
    /// Tree Map Widget Definition Size By.
    #[serde(rename = "size_by")]
    pub size_by: Option<crate::datadogV1_20270101::model::TreeMapWidgetDefinitionSizeBy>,
    /// Widget Time.
    #[serde(rename = "time")]
    pub time: Option<crate::datadogV1_20270101::model::WidgetTime>,
    /// Title of the widget.
    #[serde(rename = "title")]
    pub title: Option<String>,
    /// Widget Text Align.
    #[serde(rename = "title_align")]
    pub title_align: Option<crate::datadogV1_20270101::model::WidgetTextAlign>,
    /// Size of the title.
    #[serde(rename = "title_size")]
    pub title_size: Option<String>,
    /// Type discriminator.
    #[serde(rename = "type")]
    pub type_: crate::datadogV1_20270101::model::TreeMapWidgetDefinitionType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TreeMapWidgetDefinition {
    pub fn new(
        requests: Vec<crate::datadogV1_20270101::model::TreemapBackendRequest>,
        type_: crate::datadogV1_20270101::model::TreeMapWidgetDefinitionType,
    ) -> TreeMapWidgetDefinition {
        TreeMapWidgetDefinition {
            color_by: None,
            custom_links: None,
            description: None,
            group_by: None,
            notes: None,
            requests,
            size_by: None,
            time: None,
            title: None,
            title_align: None,
            title_size: None,
            type_,
            _unparsed: false,
        }
    }

    pub fn color_by(
        mut self,
        value: crate::datadogV1_20270101::model::TreeMapWidgetDefinitionColorBy,
    ) -> Self {
        self.color_by = Some(value);
        self
    }

    pub fn custom_links(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::WidgetCustomLink>,
    ) -> Self {
        self.custom_links = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn group_by(
        mut self,
        value: crate::datadogV1_20270101::model::TreeMapWidgetDefinitionGroupBy,
    ) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn notes(mut self, value: String) -> Self {
        self.notes = Some(value);
        self
    }

    pub fn size_by(
        mut self,
        value: crate::datadogV1_20270101::model::TreeMapWidgetDefinitionSizeBy,
    ) -> Self {
        self.size_by = Some(value);
        self
    }

    pub fn time(mut self, value: crate::datadogV1_20270101::model::WidgetTime) -> Self {
        self.time = Some(value);
        self
    }

    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }

    pub fn title_align(mut self, value: crate::datadogV1_20270101::model::WidgetTextAlign) -> Self {
        self.title_align = Some(value);
        self
    }

    pub fn title_size(mut self, value: String) -> Self {
        self.title_size = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for TreeMapWidgetDefinition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TreeMapWidgetDefinitionVisitor;
        impl<'a> Visitor<'a> for TreeMapWidgetDefinitionVisitor {
            type Value = TreeMapWidgetDefinition;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut color_by: Option<
                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionColorBy,
                > = None;
                let mut custom_links: Option<
                    Vec<crate::datadogV1_20270101::model::WidgetCustomLink>,
                > = None;
                let mut description: Option<String> = None;
                let mut group_by: Option<
                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionGroupBy,
                > = None;
                let mut notes: Option<String> = None;
                let mut requests: Option<
                    Vec<crate::datadogV1_20270101::model::TreemapBackendRequest>,
                > = None;
                let mut size_by: Option<
                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionSizeBy,
                > = None;
                let mut time: Option<crate::datadogV1_20270101::model::WidgetTime> = None;
                let mut title: Option<String> = None;
                let mut title_align: Option<crate::datadogV1_20270101::model::WidgetTextAlign> =
                    None;
                let mut title_size: Option<String> = None;
                let mut type_: Option<
                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "color_by" => {
                            if v.is_null() {
                                continue;
                            }
                            color_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _color_by) = color_by {
                                match _color_by {
                                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionColorBy::UnparsedObject(_color_by) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "custom_links" => {
                            if v.is_null() {
                                continue;
                            }
                            custom_links =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_by" => {
                            if v.is_null() {
                                continue;
                            }
                            group_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _group_by) = group_by {
                                match _group_by {
                                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionGroupBy::UnparsedObject(_group_by) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "notes" => {
                            if v.is_null() {
                                continue;
                            }
                            notes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "requests" => {
                            requests = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "size_by" => {
                            if v.is_null() {
                                continue;
                            }
                            size_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _size_by) = size_by {
                                match _size_by {
                                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionSizeBy::UnparsedObject(_size_by) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "time" => {
                            if v.is_null() {
                                continue;
                            }
                            time = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _time) = time {
                                match _time {
                                    crate::datadogV1_20270101::model::WidgetTime::UnparsedObject(_time) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "title" => {
                            if v.is_null() {
                                continue;
                            }
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title_align" => {
                            if v.is_null() {
                                continue;
                            }
                            title_align =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _title_align) = title_align {
                                match _title_align {
                                    crate::datadogV1_20270101::model::WidgetTextAlign::UnparsedObject(_title_align) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "title_size" => {
                            if v.is_null() {
                                continue;
                            }
                            title_size = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV1_20270101::model::TreeMapWidgetDefinitionType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let requests = requests.ok_or_else(|| M::Error::missing_field("requests"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = TreeMapWidgetDefinition {
                    color_by,
                    custom_links,
                    description,
                    group_by,
                    notes,
                    requests,
                    size_by,
                    time,
                    title,
                    title_align,
                    title_size,
                    type_,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TreeMapWidgetDefinitionVisitor)
    }
}
