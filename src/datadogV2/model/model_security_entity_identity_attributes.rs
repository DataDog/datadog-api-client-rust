// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Identity-provider attributes associated with the entity.
/// Every field is optional and only present when the underlying identity source provides it.
/// Array-valued fields can hold multiple values when several identity sources map to the same entity.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityEntityIdentityAttributes {
    /// Account statuses reported by identity providers.
    #[serde(rename = "accountStatus")]
    pub account_status: Option<Vec<String>>,
    /// Account status details reported by identity providers.
    #[serde(rename = "accountStatusDetail")]
    pub account_status_detail: Option<Vec<String>>,
    /// Timestamps at which the identity was created, one per identity source.
    #[serde(rename = "creationTime")]
    pub creation_time: Option<Vec<i64>>,
    /// Departments reported by identity providers.
    #[serde(rename = "department")]
    pub department: Option<Vec<String>>,
    /// Identity providers that surfaced this entity.
    #[serde(rename = "identitySource")]
    pub identity_source: Option<Vec<String>>,
    /// Job titles reported by identity providers.
    #[serde(rename = "jobTitle")]
    pub job_title: Option<Vec<String>>,
    /// Timestamps of the last password change, one per identity source.
    #[serde(rename = "lastPasswordChange")]
    pub last_password_change: Option<Vec<i64>>,
    /// Timestamps at which the identity was last seen, one per identity source.
    #[serde(rename = "lastSeen")]
    pub last_seen: Option<Vec<i64>>,
    /// MFA enforcement flags reported by identity providers.
    #[serde(rename = "mfaEnforced")]
    pub mfa_enforced: Option<Vec<String>>,
    /// MFA enrollment flags reported by identity providers.
    #[serde(rename = "mfaEnrolled")]
    pub mfa_enrolled: Option<Vec<String>>,
    /// Office locations reported by identity providers.
    #[serde(rename = "officeLocation")]
    pub office_location: Option<Vec<String>>,
    /// Principal identifier used by the identity provider.
    #[serde(rename = "principalId")]
    pub principal_id: Option<String>,
    /// User types reported by identity providers.
    #[serde(rename = "userType")]
    pub user_type: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityEntityIdentityAttributes {
    pub fn new() -> SecurityEntityIdentityAttributes {
        SecurityEntityIdentityAttributes {
            account_status: None,
            account_status_detail: None,
            creation_time: None,
            department: None,
            identity_source: None,
            job_title: None,
            last_password_change: None,
            last_seen: None,
            mfa_enforced: None,
            mfa_enrolled: None,
            office_location: None,
            principal_id: None,
            user_type: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn account_status(mut self, value: Vec<String>) -> Self {
        self.account_status = Some(value);
        self
    }

    pub fn account_status_detail(mut self, value: Vec<String>) -> Self {
        self.account_status_detail = Some(value);
        self
    }

    pub fn creation_time(mut self, value: Vec<i64>) -> Self {
        self.creation_time = Some(value);
        self
    }

    pub fn department(mut self, value: Vec<String>) -> Self {
        self.department = Some(value);
        self
    }

    pub fn identity_source(mut self, value: Vec<String>) -> Self {
        self.identity_source = Some(value);
        self
    }

    pub fn job_title(mut self, value: Vec<String>) -> Self {
        self.job_title = Some(value);
        self
    }

    pub fn last_password_change(mut self, value: Vec<i64>) -> Self {
        self.last_password_change = Some(value);
        self
    }

    pub fn last_seen(mut self, value: Vec<i64>) -> Self {
        self.last_seen = Some(value);
        self
    }

    pub fn mfa_enforced(mut self, value: Vec<String>) -> Self {
        self.mfa_enforced = Some(value);
        self
    }

    pub fn mfa_enrolled(mut self, value: Vec<String>) -> Self {
        self.mfa_enrolled = Some(value);
        self
    }

    pub fn office_location(mut self, value: Vec<String>) -> Self {
        self.office_location = Some(value);
        self
    }

    pub fn principal_id(mut self, value: String) -> Self {
        self.principal_id = Some(value);
        self
    }

    pub fn user_type(mut self, value: Vec<String>) -> Self {
        self.user_type = Some(value);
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

impl Default for SecurityEntityIdentityAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SecurityEntityIdentityAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityEntityIdentityAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityEntityIdentityAttributesVisitor {
            type Value = SecurityEntityIdentityAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut account_status: Option<Vec<String>> = None;
                let mut account_status_detail: Option<Vec<String>> = None;
                let mut creation_time: Option<Vec<i64>> = None;
                let mut department: Option<Vec<String>> = None;
                let mut identity_source: Option<Vec<String>> = None;
                let mut job_title: Option<Vec<String>> = None;
                let mut last_password_change: Option<Vec<i64>> = None;
                let mut last_seen: Option<Vec<i64>> = None;
                let mut mfa_enforced: Option<Vec<String>> = None;
                let mut mfa_enrolled: Option<Vec<String>> = None;
                let mut office_location: Option<Vec<String>> = None;
                let mut principal_id: Option<String> = None;
                let mut user_type: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "accountStatus" => {
                            if v.is_null() {
                                continue;
                            }
                            account_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "accountStatusDetail" => {
                            if v.is_null() {
                                continue;
                            }
                            account_status_detail =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "creationTime" => {
                            if v.is_null() {
                                continue;
                            }
                            creation_time =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "department" => {
                            if v.is_null() {
                                continue;
                            }
                            department = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "identitySource" => {
                            if v.is_null() {
                                continue;
                            }
                            identity_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "jobTitle" => {
                            if v.is_null() {
                                continue;
                            }
                            job_title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lastPasswordChange" => {
                            if v.is_null() {
                                continue;
                            }
                            last_password_change =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "lastSeen" => {
                            if v.is_null() {
                                continue;
                            }
                            last_seen = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "mfaEnforced" => {
                            if v.is_null() {
                                continue;
                            }
                            mfa_enforced =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "mfaEnrolled" => {
                            if v.is_null() {
                                continue;
                            }
                            mfa_enrolled =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "officeLocation" => {
                            if v.is_null() {
                                continue;
                            }
                            office_location =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "principalId" => {
                            if v.is_null() {
                                continue;
                            }
                            principal_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "userType" => {
                            if v.is_null() {
                                continue;
                            }
                            user_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = SecurityEntityIdentityAttributes {
                    account_status,
                    account_status_detail,
                    creation_time,
                    department,
                    identity_source,
                    job_title,
                    last_password_change,
                    last_seen,
                    mfa_enforced,
                    mfa_enrolled,
                    office_location,
                    principal_id,
                    user_type,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityEntityIdentityAttributesVisitor)
    }
}
