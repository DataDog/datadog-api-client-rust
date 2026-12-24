// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The multipart form used to import valid values into an incident user-defined field from a CSV file. At least one of `column_name` and `column_idx` is required. If neither is provided, the request returns HTTP 400 Bad Request.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentUserDefinedFieldValuesImportFormData {
    /// The zero-based index of the column to read values from. Takes precedence over `column_name`.
    #[serde(rename = "column_idx")]
    pub column_idx: Option<i64>,
    /// The header of the column to read values from. Matching is case-insensitive and ignores surrounding whitespace.
    #[serde(rename = "column_name")]
    pub column_name: Option<String>,
    /// A CSV file with a header row. Each distinct, non-empty value in the selected column becomes a valid value of the field.
    #[serde(rename = "file")]
    pub file: Vec<u8>,
    /// Whether to replace the field's existing valid values with the imported ones. When `false`, imported values are appended to the existing ones.
    #[serde(rename = "replace_values")]
    pub replace_values: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentUserDefinedFieldValuesImportFormData {
    pub fn new(file: Vec<u8>) -> IncidentUserDefinedFieldValuesImportFormData {
        IncidentUserDefinedFieldValuesImportFormData {
            column_idx: None,
            column_name: None,
            file,
            replace_values: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn column_idx(mut self, value: i64) -> Self {
        self.column_idx = Some(value);
        self
    }

    pub fn column_name(mut self, value: String) -> Self {
        self.column_name = Some(value);
        self
    }

    pub fn replace_values(mut self, value: bool) -> Self {
        self.replace_values = Some(value);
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

impl<'de> Deserialize<'de> for IncidentUserDefinedFieldValuesImportFormData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentUserDefinedFieldValuesImportFormDataVisitor;
        impl<'a> Visitor<'a> for IncidentUserDefinedFieldValuesImportFormDataVisitor {
            type Value = IncidentUserDefinedFieldValuesImportFormData;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut column_idx: Option<i64> = None;
                let mut column_name: Option<String> = None;
                let mut file: Option<Vec<u8>> = None;
                let mut replace_values: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "column_idx" => {
                            if v.is_null() {
                                continue;
                            }
                            column_idx = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "column_name" => {
                            if v.is_null() {
                                continue;
                            }
                            column_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "file" => {
                            file = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "replace_values" => {
                            if v.is_null() {
                                continue;
                            }
                            replace_values =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let file = file.ok_or_else(|| M::Error::missing_field("file"))?;

                let content = IncidentUserDefinedFieldValuesImportFormData {
                    column_idx,
                    column_name,
                    file,
                    replace_values,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentUserDefinedFieldValuesImportFormDataVisitor)
    }
}
