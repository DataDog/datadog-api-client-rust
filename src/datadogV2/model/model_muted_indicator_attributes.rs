// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a muted indicator.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MutedIndicatorAttributes {
    /// The user who muted the indicator. Null for globally muted indicators.
    #[serialize_always]
    #[serde(rename = "author")]
    pub author: Option<String>,
    /// The indicator value.
    #[serde(rename = "indicator")]
    pub indicator: String,
    /// The indicator type, such as `ip_address`, `domain`, or `sha256`.
    #[serde(rename = "indicator_type")]
    pub indicator_type: String,
    /// When the organization muted the indicator. Null for globally muted indicators.
    #[serialize_always]
    #[serde(rename = "muted_at")]
    pub muted_at: Option<String>,
    /// Why the indicator is muted.
    #[serialize_always]
    #[serde(rename = "reason")]
    pub reason: Option<String>,
    /// Where the indicator is muted: `global` for the Datadog known-good list, `org` for
    /// indicators muted by the organization, or `all` when both apply. To filter for `all`
    /// rows, query `scope:global AND scope:org`.
    #[serde(rename = "scope")]
    pub scope: crate::datadogV2::model::MutedIndicatorScope,
    /// The known-good source for globally muted indicators. Null for indicators muted only by the organization.
    #[serialize_always]
    #[serde(rename = "source")]
    pub source: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MutedIndicatorAttributes {
    pub fn new(
        author: Option<String>,
        indicator: String,
        indicator_type: String,
        muted_at: Option<String>,
        reason: Option<String>,
        scope: crate::datadogV2::model::MutedIndicatorScope,
        source: Option<String>,
    ) -> MutedIndicatorAttributes {
        MutedIndicatorAttributes {
            author,
            indicator,
            indicator_type,
            muted_at,
            reason,
            scope,
            source,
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

impl<'de> Deserialize<'de> for MutedIndicatorAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MutedIndicatorAttributesVisitor;
        impl<'a> Visitor<'a> for MutedIndicatorAttributesVisitor {
            type Value = MutedIndicatorAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut author: Option<Option<String>> = None;
                let mut indicator: Option<String> = None;
                let mut indicator_type: Option<String> = None;
                let mut muted_at: Option<Option<String>> = None;
                let mut reason: Option<Option<String>> = None;
                let mut scope: Option<crate::datadogV2::model::MutedIndicatorScope> = None;
                let mut source: Option<Option<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "author" => {
                            author = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "indicator" => {
                            indicator = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "indicator_type" => {
                            indicator_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "muted_at" => {
                            muted_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reason" => {
                            reason = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope" => {
                            scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _scope) = scope {
                                match _scope {
                                    crate::datadogV2::model::MutedIndicatorScope::UnparsedObject(_scope) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let author = author.ok_or_else(|| M::Error::missing_field("author"))?;
                let indicator = indicator.ok_or_else(|| M::Error::missing_field("indicator"))?;
                let indicator_type =
                    indicator_type.ok_or_else(|| M::Error::missing_field("indicator_type"))?;
                let muted_at = muted_at.ok_or_else(|| M::Error::missing_field("muted_at"))?;
                let reason = reason.ok_or_else(|| M::Error::missing_field("reason"))?;
                let scope = scope.ok_or_else(|| M::Error::missing_field("scope"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;

                let content = MutedIndicatorAttributes {
                    author,
                    indicator,
                    indicator_type,
                    muted_at,
                    reason,
                    scope,
                    source,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MutedIndicatorAttributesVisitor)
    }
}
