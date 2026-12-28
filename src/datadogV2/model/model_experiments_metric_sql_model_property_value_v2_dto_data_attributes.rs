// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Fields of a metric SQL model property value.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentsMetricSQLModelPropertyValueV2DTODataAttributes {
    /// Number of times the value appeared in the last value discovery.
    #[serde(rename = "count")]
    pub count: i64,
    /// Read-only. The value part of the breakout column name
    /// `aggregation_<AGGREGATION_SUFFIX>_<PROPERTY_SUFFIX>_<VALUE_SUFFIX>`.
    #[serde(rename = "pipeline_column_suffix")]
    pub pipeline_column_suffix: String,
    /// The property value.
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ExperimentsMetricSQLModelPropertyValueV2DTODataAttributes {
    pub fn new(
        count: i64,
        pipeline_column_suffix: String,
        value: String,
    ) -> ExperimentsMetricSQLModelPropertyValueV2DTODataAttributes {
        ExperimentsMetricSQLModelPropertyValueV2DTODataAttributes {
            count,
            pipeline_column_suffix,
            value,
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

impl<'de> Deserialize<'de> for ExperimentsMetricSQLModelPropertyValueV2DTODataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ExperimentsMetricSQLModelPropertyValueV2DTODataAttributesVisitor;
        impl<'a> Visitor<'a> for ExperimentsMetricSQLModelPropertyValueV2DTODataAttributesVisitor {
            type Value = ExperimentsMetricSQLModelPropertyValueV2DTODataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut count: Option<i64> = None;
                let mut pipeline_column_suffix: Option<String> = None;
                let mut value: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pipeline_column_suffix" => {
                            pipeline_column_suffix =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;
                let pipeline_column_suffix = pipeline_column_suffix
                    .ok_or_else(|| M::Error::missing_field("pipeline_column_suffix"))?;
                let value = value.ok_or_else(|| M::Error::missing_field("value"))?;

                let content = ExperimentsMetricSQLModelPropertyValueV2DTODataAttributes {
                    count,
                    pipeline_column_suffix,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(ExperimentsMetricSQLModelPropertyValueV2DTODataAttributesVisitor)
    }
}
