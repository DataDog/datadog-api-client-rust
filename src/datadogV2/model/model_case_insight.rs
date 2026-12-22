// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A link from a work item to a related resource, in Datadog or at an external URL, which gives the work item
/// its context.
/// The `type` and `resource_id` pair identifies the insight, so a work item holds each resource at most once.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CaseInsight {
    /// The path of the resource in Datadog (for example, `/security/signals?event=<signal_id>`,
    /// `/error-tracking/issue/<issue_id>`, or `/monitors/<monitor_id>`), or an absolute URL
    /// for `EXTERNAL_URL` insights (for example, `<https://github.com/<owner>/<repo>/pull/<number>`>).
    #[serde(rename = "ref")]
    pub ref_: String,
    /// The ID of the resource in its own product, for example a security signal ID, an Error Tracking issue UUID
    /// (required to be a UUID for `ERROR_TRACKING`), or a monitor ID.
    /// For `EXTERNAL_URL` or `DD_DEFAULT` insights without a separate product ID, pass the URL or path from `ref`.
    /// For GitHub pull requests (`EXTERNAL_URL`), use the canonical PR URL
    /// (`<https://github.com/<owner>/<repo>/pull/<number>`,> without trailing slashes, `/files`, query parameters,
    /// or fragments) so PR enrichment and status sync match the work item.
    /// When removing an insight, use its stored `resource_id`.
    /// Products that link their resources back to the work item find it through this ID, and `type` + `resource_id`
    /// identify the insight for deduplication and removal.
    #[serde(rename = "resource_id")]
    pub resource_id: String,
    /// The type of resource linked to the work item as contextual evidence. Each type corresponds to a Datadog product signal (for example, a security finding, a monitor alert, or an incident) or an external link. Use `EXTERNAL_URL` for GitHub pull requests and other external links, and `DD_DEFAULT` for general Datadog resource links. `SCM_URL` and `RUM_RECOMMENDATION` are deprecated and retained for compatibility with existing work items.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::CaseInsightType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CaseInsight {
    pub fn new(
        ref_: String,
        resource_id: String,
        type_: crate::datadogV2::model::CaseInsightType,
    ) -> CaseInsight {
        CaseInsight {
            ref_,
            resource_id,
            type_,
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

impl<'de> Deserialize<'de> for CaseInsight {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CaseInsightVisitor;
        impl<'a> Visitor<'a> for CaseInsightVisitor {
            type Value = CaseInsight;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut ref_: Option<String> = None;
                let mut resource_id: Option<String> = None;
                let mut type_: Option<crate::datadogV2::model::CaseInsightType> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "ref" => {
                            ref_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_id" => {
                            resource_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::CaseInsightType::UnparsedObject(
                                        _type_,
                                    ) => {
                                        _unparsed = true;
                                    }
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
                let ref_ = ref_.ok_or_else(|| M::Error::missing_field("ref_"))?;
                let resource_id =
                    resource_id.ok_or_else(|| M::Error::missing_field("resource_id"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = CaseInsight {
                    ref_,
                    resource_id,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CaseInsightVisitor)
    }
}
