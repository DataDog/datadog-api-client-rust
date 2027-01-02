// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Distribution Backend Request Audit Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DistributionBackendRequestAuditQuery {
    /// Log Query Definition.
    #[serde(rename = "audit_query")]
    pub audit_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    /// Request Style.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::RequestStyle>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DistributionBackendRequestAuditQuery {
    pub fn new(
        audit_query: crate::datadogV1_20270101::model::LogQueryDefinition,
    ) -> DistributionBackendRequestAuditQuery {
        DistributionBackendRequestAuditQuery {
            audit_query,
            style: None,
            _unparsed: false,
        }
    }

    pub fn style(mut self, value: crate::datadogV1_20270101::model::RequestStyle) -> Self {
        self.style = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for DistributionBackendRequestAuditQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DistributionBackendRequestAuditQueryVisitor;
        impl<'a> Visitor<'a> for DistributionBackendRequestAuditQueryVisitor {
            type Value = DistributionBackendRequestAuditQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut audit_query: Option<crate::datadogV1_20270101::model::LogQueryDefinition> =
                    None;
                let mut style: Option<crate::datadogV1_20270101::model::RequestStyle> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "audit_query" => {
                            audit_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "style" => {
                            if v.is_null() {
                                continue;
                            }
                            style = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let audit_query =
                    audit_query.ok_or_else(|| M::Error::missing_field("audit_query"))?;

                let content = DistributionBackendRequestAuditQuery {
                    audit_query,
                    style,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DistributionBackendRequestAuditQueryVisitor)
    }
}
