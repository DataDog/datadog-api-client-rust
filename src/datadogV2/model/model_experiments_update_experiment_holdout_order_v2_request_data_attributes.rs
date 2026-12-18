// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Complete ordered list of active managed selective holdout UUIDs.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes {
    /// Non-empty ordered list of distinct managed selective holdout UUIDs.
    #[serde(rename = "holdout_ids")]
    pub holdout_ids: Vec<uuid::Uuid>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes {
    pub fn new(
        holdout_ids: Vec<uuid::Uuid>,
    ) -> ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes {
        ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes {
            holdout_ids,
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

impl<'de> Deserialize<'de> for ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributesVisitor;
        impl<'a> Visitor<'a> for ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributesVisitor {
            type Value = ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut holdout_ids: Option<Vec<uuid::Uuid>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "holdout_ids" => {
                            holdout_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let holdout_ids =
                    holdout_ids.ok_or_else(|| M::Error::missing_field("holdout_ids"))?;

                let content = ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes {
                    holdout_ids,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributesVisitor)
    }
}
