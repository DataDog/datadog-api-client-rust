// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Distribution Backend Request Apm Stats Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DistributionBackendRequestApmStatsQuery {
    /// Apm Stats Query.
    #[serde(rename = "apm_stats_query")]
    pub apm_stats_query: crate::datadogV1_20270101::model::ApmStatsQuery,
    /// Request Style.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::RequestStyle>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DistributionBackendRequestApmStatsQuery {
    pub fn new(
        apm_stats_query: crate::datadogV1_20270101::model::ApmStatsQuery,
    ) -> DistributionBackendRequestApmStatsQuery {
        DistributionBackendRequestApmStatsQuery {
            apm_stats_query,
            style: None,
            _unparsed: false,
        }
    }

    pub fn style(mut self, value: crate::datadogV1_20270101::model::RequestStyle) -> Self {
        self.style = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for DistributionBackendRequestApmStatsQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DistributionBackendRequestApmStatsQueryVisitor;
        impl<'a> Visitor<'a> for DistributionBackendRequestApmStatsQueryVisitor {
            type Value = DistributionBackendRequestApmStatsQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut apm_stats_query: Option<crate::datadogV1_20270101::model::ApmStatsQuery> =
                    None;
                let mut style: Option<crate::datadogV1_20270101::model::RequestStyle> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "apm_stats_query" => {
                            apm_stats_query =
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
                let apm_stats_query =
                    apm_stats_query.ok_or_else(|| M::Error::missing_field("apm_stats_query"))?;

                let content = DistributionBackendRequestApmStatsQuery {
                    apm_stats_query,
                    style,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DistributionBackendRequestApmStatsQueryVisitor)
    }
}
