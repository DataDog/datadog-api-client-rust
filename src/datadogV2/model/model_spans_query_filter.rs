// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The search and filter query settings.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SpansQueryFilter {
    /// The minimum time for the requested spans, supports date-time ISO8601, date math, and regular timestamps (milliseconds).
    /// Pass a string, such as `"now-15m"` or an ISO8601 timestamp. In JavaScript, use
    /// `startDate.toISOString()` to convert the start `Date` to a string before passing it.
    #[serde(rename = "from")]
    pub from: Option<String>,
    /// The search query, following the
    /// [span search syntax](<https://docs.datadoghq.com/tracing/trace_explorer/query_syntax/>).
    /// Reserved fields (`service`, `env`, `version`, `resource_name`, `operation_name`, `status`, `span_id`,
    /// `trace_id`, `type`) take no `@` prefix, and neither do tags such as `host` or primary tags such as
    /// `datacenter`. Span attributes need one, for example `@span.kind:server` or `@http.status_code:500`.
    /// Wrap values that contain special characters such as `:`, `{`, `}`, `(`, `)`, or spaces in double quotes,
    /// for example `@http.route:"/api/v1/users/{id}"` or `resource_name:"GET /api/v1/users"`.
    /// Wildcards do not work inside quotes, so to combine a wildcard with special characters, escape each one
    /// with `\` instead, for example `resource_name:Clients\:\:*`.
    #[serde(rename = "query")]
    pub query: Option<String>,
    /// The maximum time for the requested spans, supports date-time ISO8601, date math, and regular timestamps (milliseconds).
    /// Pass a string, such as `"now"` or an ISO8601 timestamp. In JavaScript, use
    /// `endDate.toISOString()` to convert the end `Date` to a string before passing it.
    #[serde(rename = "to")]
    pub to: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SpansQueryFilter {
    pub fn new() -> SpansQueryFilter {
        SpansQueryFilter {
            from: None,
            query: None,
            to: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn from(mut self, value: String) -> Self {
        self.from = Some(value);
        self
    }

    pub fn query(mut self, value: String) -> Self {
        self.query = Some(value);
        self
    }

    pub fn to(mut self, value: String) -> Self {
        self.to = Some(value);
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

impl Default for SpansQueryFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SpansQueryFilter {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SpansQueryFilterVisitor;
        impl<'a> Visitor<'a> for SpansQueryFilterVisitor {
            type Value = SpansQueryFilter;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut from: Option<String> = None;
                let mut query: Option<String> = None;
                let mut to: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "from" => {
                            if v.is_null() {
                                continue;
                            }
                            from = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            if v.is_null() {
                                continue;
                            }
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "to" => {
                            if v.is_null() {
                                continue;
                            }
                            to = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = SpansQueryFilter {
                    from,
                    query,
                    to,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SpansQueryFilterVisitor)
    }
}
