// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Defines how the `datadog_metrics` destination routes matching metrics to a Datadog
/// organization using a specific API key.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineDatadogMetricsDestinationRoute {
    /// Name of the environment variable or secret that stores the Datadog API key used by this route.
    #[serde(rename = "api_key_key")]
    pub api_key_key: String,
    /// A Datadog metrics search query on metric name and tags that determines which
    /// metrics are forwarded using this route. Query the `name` and `tags` fields, for
    /// example `name:checkout.*` or `tags:(env\:prod)`. A bare tag query such as `env:prod`
    /// matches no metrics. This destination can also receive metrics from a Generate
    /// Metrics processor in `logs` and `traces` pipelines. The query uses metrics search
    /// syntax there too, even in a `logs` pipeline that uses the legacy search syntax.
    #[serde(rename = "include")]
    pub include: String,
    /// A human-readable name for this route.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Unique identifier for this route. It must be unique across the pipeline,
    /// including other component IDs and route IDs.
    #[serde(rename = "route_id")]
    pub route_id: String,
    /// Datadog site key where matching metrics are sent, for example `us1` or `eu`
    /// (case-insensitive). See [Datadog Sites](<https://docs.datadoghq.com/getting_started/site/>).
    #[serde(rename = "site")]
    pub site: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineDatadogMetricsDestinationRoute {
    pub fn new(
        api_key_key: String,
        include: String,
        route_id: String,
        site: String,
    ) -> ObservabilityPipelineDatadogMetricsDestinationRoute {
        ObservabilityPipelineDatadogMetricsDestinationRoute {
            api_key_key,
            include,
            name: None,
            route_id,
            site,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineDatadogMetricsDestinationRoute {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineDatadogMetricsDestinationRouteVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineDatadogMetricsDestinationRouteVisitor {
            type Value = ObservabilityPipelineDatadogMetricsDestinationRoute;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut api_key_key: Option<String> = None;
                let mut include: Option<String> = None;
                let mut name: Option<String> = None;
                let mut route_id: Option<String> = None;
                let mut site: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "api_key_key" => {
                            api_key_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "include" => {
                            include = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "route_id" => {
                            route_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "site" => {
                            site = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let api_key_key =
                    api_key_key.ok_or_else(|| M::Error::missing_field("api_key_key"))?;
                let include = include.ok_or_else(|| M::Error::missing_field("include"))?;
                let route_id = route_id.ok_or_else(|| M::Error::missing_field("route_id"))?;
                let site = site.ok_or_else(|| M::Error::missing_field("site"))?;

                let content = ObservabilityPipelineDatadogMetricsDestinationRoute {
                    api_key_key,
                    include,
                    name,
                    route_id,
                    site,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineDatadogMetricsDestinationRouteVisitor)
    }
}
