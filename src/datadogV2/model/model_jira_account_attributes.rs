// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a Jira account
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JiraAccountAttributes {
    /// The ID of the Atlassian OAuth 2.0 account linked to this Jira account. Only present for accounts connected with OAuth 2.0.
    #[serde(rename = "atlassian_oauth_account_id")]
    pub atlassian_oauth_account_id: Option<uuid::Uuid>,
    /// The Atlassian cloud ID of the Jira site. Only present for accounts connected with OAuth 2.0.
    #[serde(rename = "cloud_id")]
    pub cloud_id: Option<uuid::Uuid>,
    /// The consumer key for the Jira account. Null for accounts connected with OAuth 2.0.
    #[serialize_always]
    #[serde(rename = "consumer_key")]
    pub consumer_key: Option<String>,
    /// The Atlassian user that authorized the OAuth 2.0 connection. Only present for accounts connected with OAuth 2.0.
    #[serde(rename = "external_user_account")]
    pub external_user_account: Option<crate::datadogV2::model::JiraAccountExternalUserAccount>,
    /// Timestamp when the OAuth 2.0 connection was installed. Only present for accounts connected with OAuth 2.0.
    #[serde(rename = "installed_at")]
    pub installed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The URL of the Jira instance
    #[serde(rename = "instance_url")]
    pub instance_url: String,
    /// Timestamp of the last webhook received
    #[serde(rename = "last_webhook_timestamp")]
    pub last_webhook_timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// Status of the OAuth 2.0 connection for a Jira account. Only present for accounts connected with OAuth 2.0.
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::JiraAccountStatus>,
    /// Details about the status of the OAuth 2.0 connection, such as the reason for an error.
    #[serde(rename = "status_message")]
    pub status_message: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl JiraAccountAttributes {
    pub fn new(consumer_key: Option<String>, instance_url: String) -> JiraAccountAttributes {
        JiraAccountAttributes {
            atlassian_oauth_account_id: None,
            cloud_id: None,
            consumer_key,
            external_user_account: None,
            installed_at: None,
            instance_url,
            last_webhook_timestamp: None,
            status: None,
            status_message: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn atlassian_oauth_account_id(mut self, value: uuid::Uuid) -> Self {
        self.atlassian_oauth_account_id = Some(value);
        self
    }

    pub fn cloud_id(mut self, value: uuid::Uuid) -> Self {
        self.cloud_id = Some(value);
        self
    }

    pub fn external_user_account(
        mut self,
        value: crate::datadogV2::model::JiraAccountExternalUserAccount,
    ) -> Self {
        self.external_user_account = Some(value);
        self
    }

    pub fn installed_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.installed_at = Some(value);
        self
    }

    pub fn last_webhook_timestamp(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.last_webhook_timestamp = Some(value);
        self
    }

    pub fn status(mut self, value: crate::datadogV2::model::JiraAccountStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn status_message(mut self, value: String) -> Self {
        self.status_message = Some(value);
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

impl<'de> Deserialize<'de> for JiraAccountAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct JiraAccountAttributesVisitor;
        impl<'a> Visitor<'a> for JiraAccountAttributesVisitor {
            type Value = JiraAccountAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut atlassian_oauth_account_id: Option<uuid::Uuid> = None;
                let mut cloud_id: Option<uuid::Uuid> = None;
                let mut consumer_key: Option<Option<String>> = None;
                let mut external_user_account: Option<
                    crate::datadogV2::model::JiraAccountExternalUserAccount,
                > = None;
                let mut installed_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut instance_url: Option<String> = None;
                let mut last_webhook_timestamp: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut status: Option<crate::datadogV2::model::JiraAccountStatus> = None;
                let mut status_message: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "atlassian_oauth_account_id" => {
                            if v.is_null() {
                                continue;
                            }
                            atlassian_oauth_account_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cloud_id" => {
                            if v.is_null() {
                                continue;
                            }
                            cloud_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "consumer_key" => {
                            consumer_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "external_user_account" => {
                            if v.is_null() {
                                continue;
                            }
                            external_user_account =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "installed_at" => {
                            if v.is_null() {
                                continue;
                            }
                            installed_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "instance_url" => {
                            instance_url =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_webhook_timestamp" => {
                            if v.is_null() {
                                continue;
                            }
                            last_webhook_timestamp =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::JiraAccountStatus::UnparsedObject(
                                        _status,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "status_message" => {
                            if v.is_null() {
                                continue;
                            }
                            status_message =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let consumer_key =
                    consumer_key.ok_or_else(|| M::Error::missing_field("consumer_key"))?;
                let instance_url =
                    instance_url.ok_or_else(|| M::Error::missing_field("instance_url"))?;

                let content = JiraAccountAttributes {
                    atlassian_oauth_account_id,
                    cloud_id,
                    consumer_key,
                    external_user_account,
                    installed_at,
                    instance_url,
                    last_webhook_timestamp,
                    status,
                    status_message,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(JiraAccountAttributesVisitor)
    }
}
