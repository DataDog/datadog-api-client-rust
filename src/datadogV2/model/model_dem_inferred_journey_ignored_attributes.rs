// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an inferred journey that the current user dismissed. A dismissal applies only to the current user, not to the whole team.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DemInferredJourneyIgnoredAttributes {
    /// Timestamp when the inferred journey was first observed.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// An optional description of the inferred journey.
    #[serde(
        rename = "description",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub description: Option<Option<String>>,
    /// Timestamp when the inferred journey was ignored.
    #[serde(rename = "ignored_at")]
    pub ignored_at: chrono::DateTime<chrono::Utc>,
    /// The saved RUM definition for a journey. `rum_steps` contains the ordered start and stop boundaries of the parent journey. `variants` contains saved named subflows and their ordered intermediate steps. Each variant applies between the parent boundaries and uses the applicable parent, node, and variant filters.
    #[serde(rename = "journey_rum")]
    pub journey_rum: crate::datadogV2::model::DemJourneyRum,
    /// The name of the inferred journey.
    #[serde(rename = "name")]
    pub name: String,
    /// The organization ID that owns this inferred journey.
    #[serde(rename = "org_id")]
    pub org_id: i64,
    /// The current technical health of the journey, evaluated from its contributing signals. Technical health is separate from journey conversion and observed user outcomes. An unknown or no-data state doesn't indicate a specific cause.
    #[serde(rename = "state")]
    pub state: Option<crate::datadogV2::model::DemJourneyState>,
    /// List of tags associated with a DEM resource.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    /// A test suite associated with a DEM resource.
    #[serde(rename = "test_suite")]
    pub test_suite: Option<crate::datadogV2::model::DemTestSuiteNested>,
    /// List of variants associated with a DEM journey.
    #[serde(rename = "variants")]
    pub variants: Option<Vec<crate::datadogV2::model::DemVariant>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DemInferredJourneyIgnoredAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        ignored_at: chrono::DateTime<chrono::Utc>,
        journey_rum: crate::datadogV2::model::DemJourneyRum,
        name: String,
        org_id: i64,
        tags: Vec<String>,
    ) -> DemInferredJourneyIgnoredAttributes {
        DemInferredJourneyIgnoredAttributes {
            created_at,
            description: None,
            ignored_at,
            journey_rum,
            name,
            org_id,
            state: None,
            tags,
            test_suite: None,
            variants: None,
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: Option<String>) -> Self {
        self.description = Some(value);
        self
    }

    pub fn state(mut self, value: crate::datadogV2::model::DemJourneyState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn test_suite(mut self, value: crate::datadogV2::model::DemTestSuiteNested) -> Self {
        self.test_suite = Some(value);
        self
    }

    pub fn variants(mut self, value: Vec<crate::datadogV2::model::DemVariant>) -> Self {
        self.variants = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for DemInferredJourneyIgnoredAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DemInferredJourneyIgnoredAttributesVisitor;
        impl<'a> Visitor<'a> for DemInferredJourneyIgnoredAttributesVisitor {
            type Value = DemInferredJourneyIgnoredAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut description: Option<Option<String>> = None;
                let mut ignored_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut journey_rum: Option<crate::datadogV2::model::DemJourneyRum> = None;
                let mut name: Option<String> = None;
                let mut org_id: Option<i64> = None;
                let mut state: Option<crate::datadogV2::model::DemJourneyState> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut test_suite: Option<crate::datadogV2::model::DemTestSuiteNested> = None;
                let mut variants: Option<Vec<crate::datadogV2::model::DemVariant>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ignored_at" => {
                            ignored_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "journey_rum" => {
                            journey_rum =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "org_id" => {
                            org_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "state" => {
                            if v.is_null() {
                                continue;
                            }
                            state = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "test_suite" => {
                            if v.is_null() {
                                continue;
                            }
                            test_suite = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "variants" => {
                            if v.is_null() {
                                continue;
                            }
                            variants = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let ignored_at = ignored_at.ok_or_else(|| M::Error::missing_field("ignored_at"))?;
                let journey_rum =
                    journey_rum.ok_or_else(|| M::Error::missing_field("journey_rum"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let org_id = org_id.ok_or_else(|| M::Error::missing_field("org_id"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;

                let content = DemInferredJourneyIgnoredAttributes {
                    created_at,
                    description,
                    ignored_at,
                    journey_rum,
                    name,
                    org_id,
                    state,
                    tags,
                    test_suite,
                    variants,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DemInferredJourneyIgnoredAttributesVisitor)
    }
}
