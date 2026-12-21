// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// A notebook or nested folder contained directly in a notebook folder.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum FolderItemData {
    FolderNotebookData(Box<crate::datadogV2::model::FolderNotebookData>),
    FolderData(Box<crate::datadogV2::model::FolderData>),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for FolderItemData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<Box<crate::datadogV2::model::FolderNotebookData>>(
            value.clone(),
        ) {
            if !_v._unparsed {
                return Ok(FolderItemData::FolderNotebookData(_v));
            }
        }
        if let Ok(_v) =
            serde_json::from_value::<Box<crate::datadogV2::model::FolderData>>(value.clone())
        {
            if !_v._unparsed {
                return Ok(FolderItemData::FolderData(_v));
            }
        }

        return Ok(FolderItemData::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
