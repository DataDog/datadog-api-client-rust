// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Custom Topology Map Inline Nodes Data.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CustomTopologyMapInlineNodesData {
    /// Tabular data describing each node, in columnar storage:
    ///
    ///     +-----------+
    ///     | title     |
    ///     | subtitle  |
    ///     +-----------|
    ///     | values[0] |
    ///     | values[1] |
    ///     | ...       |
    ///     +-----------+
    ///
    /// - `id` (required, string): node identity.
    /// - `title` (string): node label.
    /// - `subtitle` (string): node sub-label.
    /// - `values[0]`, `values[1]`, … (scalar): positional value slots.
    ///
    /// As a special case, columns: [] is allowed and means, "no nodes".
    #[serde(rename = "columns")]
    pub columns: Vec<crate::datadogV1_20270101::model::CustomTopologyMapInlineNodeColumn>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CustomTopologyMapInlineNodesData {
    pub fn new(
        columns: Vec<crate::datadogV1_20270101::model::CustomTopologyMapInlineNodeColumn>,
    ) -> CustomTopologyMapInlineNodesData {
        CustomTopologyMapInlineNodesData {
            columns,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for CustomTopologyMapInlineNodesData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CustomTopologyMapInlineNodesDataVisitor;
        impl<'a> Visitor<'a> for CustomTopologyMapInlineNodesDataVisitor {
            type Value = CustomTopologyMapInlineNodesData;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut columns: Option<
                    Vec<crate::datadogV1_20270101::model::CustomTopologyMapInlineNodeColumn>,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "columns" => {
                            columns = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let columns = columns.ok_or_else(|| M::Error::missing_field("columns"))?;

                let content = CustomTopologyMapInlineNodesData { columns, _unparsed };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CustomTopologyMapInlineNodesDataVisitor)
    }
}
