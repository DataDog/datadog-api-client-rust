// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The `amazon_s3` destination sends your logs in Datadog-rehydratable format to an Amazon S3 bucket for archiving.
///
/// **Supported pipeline types:** logs
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineAmazonS3Destination {
    /// Archive Search settings for this Amazon S3 destination.
    /// The object and its fields are optional and accept null.
    /// The API matches field names case-insensitively and can return the names as submitted.
    /// Use the documented spelling with generated clients.
    #[serde(
        rename = "archive_search",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub archive_search: Option<
        Option<crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationArchiveSearch>,
    >,
    /// AWS authentication credentials used for accessing AWS services such as S3.
    /// If omitted, the system’s default credentials are used (for example, the IAM role and environment variables).
    #[serde(rename = "auth")]
    pub auth: Option<crate::datadogV2::model::ObservabilityPipelineAwsAuth>,
    /// S3 bucket name.
    #[serde(rename = "bucket")]
    pub bucket: String,
    /// Configuration for buffer settings on destination components.
    #[serde(rename = "buffer")]
    pub buffer: Option<crate::datadogV2::model::ObservabilityPipelineBufferOptions>,
    /// Compression configuration for archived logs. When omitted, logs are compressed with gzip
    /// for backward compatibility.
    #[serde(rename = "compression")]
    pub compression:
        Option<crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationCompression>,
    /// Unique identifier for the destination component.
    #[serde(rename = "id")]
    pub id: String,
    /// A list of component IDs whose output is used as the `input` for this component.
    #[serde(rename = "inputs")]
    pub inputs: Vec<String>,
    /// Optional prefix for object keys.
    #[serde(rename = "key_prefix")]
    pub key_prefix: Option<String>,
    /// AWS region of the S3 bucket.
    #[serde(rename = "region")]
    pub region: String,
    /// Server-side encryption type for Amazon S3.
    #[serde(rename = "server_side_encryption")]
    pub server_side_encryption: Option<
        crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationServerSideEncryption,
    >,
    /// The AWS KMS key ID used for SSE-KMS encryption.
    /// Only applies when `server_side_encryption` is set to `aws:kms`.
    #[serde(rename = "ssekms_key_id")]
    pub ssekms_key_id: Option<String>,
    /// S3 storage class.
    #[serde(rename = "storage_class")]
    pub storage_class:
        crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationStorageClass,
    /// Configuration for enabling TLS encryption between the pipeline component and external services.
    #[serde(rename = "tls")]
    pub tls: Option<crate::datadogV2::model::ObservabilityPipelineTls>,
    /// The destination type. Always `amazon_s3`.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineAmazonS3Destination {
    pub fn new(
        bucket: String,
        id: String,
        inputs: Vec<String>,
        region: String,
        storage_class: crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationStorageClass,
        type_: crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationType,
    ) -> ObservabilityPipelineAmazonS3Destination {
        ObservabilityPipelineAmazonS3Destination {
            archive_search: None,
            auth: None,
            bucket,
            buffer: None,
            compression: None,
            id,
            inputs,
            key_prefix: None,
            region,
            server_side_encryption: None,
            ssekms_key_id: None,
            storage_class,
            tls: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn archive_search(
        mut self,
        value: Option<
            crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationArchiveSearch,
        >,
    ) -> Self {
        self.archive_search = Some(value);
        self
    }

    pub fn auth(mut self, value: crate::datadogV2::model::ObservabilityPipelineAwsAuth) -> Self {
        self.auth = Some(value);
        self
    }

    pub fn buffer(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineBufferOptions,
    ) -> Self {
        self.buffer = Some(value);
        self
    }

    pub fn compression(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationCompression,
    ) -> Self {
        self.compression = Some(value);
        self
    }

    pub fn key_prefix(mut self, value: String) -> Self {
        self.key_prefix = Some(value);
        self
    }

    pub fn server_side_encryption(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationServerSideEncryption,
    ) -> Self {
        self.server_side_encryption = Some(value);
        self
    }

    pub fn ssekms_key_id(mut self, value: String) -> Self {
        self.ssekms_key_id = Some(value);
        self
    }

    pub fn tls(mut self, value: crate::datadogV2::model::ObservabilityPipelineTls) -> Self {
        self.tls = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineAmazonS3Destination {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineAmazonS3DestinationVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineAmazonS3DestinationVisitor {
            type Value = ObservabilityPipelineAmazonS3Destination;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut archive_search: Option<Option<crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationArchiveSearch>> = None;
                let mut auth: Option<crate::datadogV2::model::ObservabilityPipelineAwsAuth> = None;
                let mut bucket: Option<String> = None;
                let mut buffer: Option<
                    crate::datadogV2::model::ObservabilityPipelineBufferOptions,
                > = None;
                let mut compression: Option<
                    crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationCompression,
                > = None;
                let mut id: Option<String> = None;
                let mut inputs: Option<Vec<String>> = None;
                let mut key_prefix: Option<String> = None;
                let mut region: Option<String> = None;
                let mut server_side_encryption: Option<crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationServerSideEncryption> = None;
                let mut ssekms_key_id: Option<String> = None;
                let mut storage_class: Option<
                    crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationStorageClass,
                > = None;
                let mut tls: Option<crate::datadogV2::model::ObservabilityPipelineTls> = None;
                let mut type_: Option<
                    crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "archive_search" => {
                            archive_search =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "auth" => {
                            if v.is_null() {
                                continue;
                            }
                            auth = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "bucket" => {
                            bucket = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "buffer" => {
                            if v.is_null() {
                                continue;
                            }
                            buffer = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _buffer) = buffer {
                                match _buffer {
                                    crate::datadogV2::model::ObservabilityPipelineBufferOptions::UnparsedObject(_buffer) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "compression" => {
                            if v.is_null() {
                                continue;
                            }
                            compression =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _compression) = compression {
                                match _compression {
                                    crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationCompression::UnparsedObject(_compression) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "inputs" => {
                            inputs = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "key_prefix" => {
                            if v.is_null() {
                                continue;
                            }
                            key_prefix = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "region" => {
                            region = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "server_side_encryption" => {
                            if v.is_null() {
                                continue;
                            }
                            server_side_encryption =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _server_side_encryption) = server_side_encryption {
                                match _server_side_encryption {
                                    crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationServerSideEncryption::UnparsedObject(_server_side_encryption) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "ssekms_key_id" => {
                            if v.is_null() {
                                continue;
                            }
                            ssekms_key_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "storage_class" => {
                            storage_class =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _storage_class) = storage_class {
                                match _storage_class {
                                    crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationStorageClass::UnparsedObject(_storage_class) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tls" => {
                            if v.is_null() {
                                continue;
                            }
                            tls = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::ObservabilityPipelineAmazonS3DestinationType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let bucket = bucket.ok_or_else(|| M::Error::missing_field("bucket"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let inputs = inputs.ok_or_else(|| M::Error::missing_field("inputs"))?;
                let region = region.ok_or_else(|| M::Error::missing_field("region"))?;
                let storage_class =
                    storage_class.ok_or_else(|| M::Error::missing_field("storage_class"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = ObservabilityPipelineAmazonS3Destination {
                    archive_search,
                    auth,
                    bucket,
                    buffer,
                    compression,
                    id,
                    inputs,
                    key_prefix,
                    region,
                    server_side_encryption,
                    ssekms_key_id,
                    storage_class,
                    tls,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineAmazonS3DestinationVisitor)
    }
}
