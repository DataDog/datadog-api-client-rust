// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Synthetic test configurations.
/// Search responses also include `total` (matches before per-test access filtering) and `facets` (value counts).
/// `total` can report 10,000 even when more tests match. Do not treat that value as an exact total.
/// In TypeScript, these are available as `response.additionalProperties?.total` and
/// `response.additionalProperties?.facets`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SyntheticsListTestsResponse {
    /// Metadata for paginated responses from the Get the list of all Synthetic tests endpoint.
    /// The Search Synthetic tests with filters endpoint does not return this metadata.
    #[serde(rename = "meta")]
    pub meta: Option<crate::datadogV1::model::SyntheticsListTestsResponseMeta>,
    /// Array of Synthetic tests configuration.
    #[serde(rename = "tests")]
    pub tests: Option<Vec<crate::datadogV1::model::SyntheticsTestDetailsWithoutSteps>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SyntheticsListTestsResponse {
    pub fn new() -> SyntheticsListTestsResponse {
        SyntheticsListTestsResponse {
            meta: None,
            tests: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn meta(mut self, value: crate::datadogV1::model::SyntheticsListTestsResponseMeta) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn tests(
        mut self,
        value: Vec<crate::datadogV1::model::SyntheticsTestDetailsWithoutSteps>,
    ) -> Self {
        self.tests = Some(value);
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

impl Default for SyntheticsListTestsResponse {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SyntheticsListTestsResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SyntheticsListTestsResponseVisitor;
        impl<'a> Visitor<'a> for SyntheticsListTestsResponseVisitor {
            type Value = SyntheticsListTestsResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut meta: Option<crate::datadogV1::model::SyntheticsListTestsResponseMeta> =
                    None;
                let mut tests: Option<
                    Vec<crate::datadogV1::model::SyntheticsTestDetailsWithoutSteps>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "meta" => {
                            if v.is_null() {
                                continue;
                            }
                            meta = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tests" => {
                            if v.is_null() {
                                continue;
                            }
                            tests = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = SyntheticsListTestsResponse {
                    meta,
                    tests,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SyntheticsListTestsResponseVisitor)
    }
}
