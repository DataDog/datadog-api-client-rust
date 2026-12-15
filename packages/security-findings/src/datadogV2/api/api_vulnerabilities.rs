// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

/// GetSBOMOptionalParams is a struct for passing parameters to the method [`VulnerabilitiesAPI::get_sbom`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetSBOMOptionalParams {
    /// The container image `repo_digest` for the SBOM request. When the requested asset type is 'Image', this filter is mandatory.
    pub filter_repo_digest: Option<String>,
    /// The standard of the SBOM.
    pub ext_format: Option<crate::datadogV2::model::SBOMFormat>,
}

impl GetSBOMOptionalParams {
    /// The container image `repo_digest` for the SBOM request. When the requested asset type is 'Image', this filter is mandatory.
    pub fn filter_repo_digest(mut self, value: String) -> Self {
        self.filter_repo_digest = Some(value);
        self
    }
    /// The standard of the SBOM.
    pub fn ext_format(mut self, value: crate::datadogV2::model::SBOMFormat) -> Self {
        self.ext_format = Some(value);
        self
    }
}

/// ListAssetsSBOMsOptionalParams is a struct for passing parameters to the method [`VulnerabilitiesAPI::list_assets_sbo_ms`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListAssetsSBOMsOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub page_token: Option<String>,
    /// The page number to be retrieved. It should be equal to or greater than 1.
    pub page_number: Option<i64>,
    /// The type of the assets for the SBOM request. Required for initial requests (when no `page[token]` is provided). Infrastructure types (`Host`, `HostImage`, `Image`, `ServerlessFunctionCode`) and code types (`Repository`, `Service`) cannot be mixed in the same request.
    pub filter_asset_type: Option<crate::datadogV2::model::AssetType>,
    /// The name of the asset for the SBOM request.
    pub filter_asset_name: Option<String>,
    /// The name of the component that is a dependency of an asset.
    pub filter_package_name: Option<String>,
    /// The version of the component that is a dependency of an asset.
    pub filter_package_version: Option<String>,
    /// The software license name of the component that is a dependency of an asset.
    pub filter_license_name: Option<String>,
    /// The software license type of the component that is a dependency of an asset.
    pub filter_license_type: Option<crate::datadogV2::model::SBOMComponentLicenseType>,
}

impl ListAssetsSBOMsOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub fn page_token(mut self, value: String) -> Self {
        self.page_token = Some(value);
        self
    }
    /// The page number to be retrieved. It should be equal to or greater than 1.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// The type of the assets for the SBOM request. Required for initial requests (when no `page[token]` is provided). Infrastructure types (`Host`, `HostImage`, `Image`, `ServerlessFunctionCode`) and code types (`Repository`, `Service`) cannot be mixed in the same request.
    pub fn filter_asset_type(mut self, value: crate::datadogV2::model::AssetType) -> Self {
        self.filter_asset_type = Some(value);
        self
    }
    /// The name of the asset for the SBOM request.
    pub fn filter_asset_name(mut self, value: String) -> Self {
        self.filter_asset_name = Some(value);
        self
    }
    /// The name of the component that is a dependency of an asset.
    pub fn filter_package_name(mut self, value: String) -> Self {
        self.filter_package_name = Some(value);
        self
    }
    /// The version of the component that is a dependency of an asset.
    pub fn filter_package_version(mut self, value: String) -> Self {
        self.filter_package_version = Some(value);
        self
    }
    /// The software license name of the component that is a dependency of an asset.
    pub fn filter_license_name(mut self, value: String) -> Self {
        self.filter_license_name = Some(value);
        self
    }
    /// The software license type of the component that is a dependency of an asset.
    pub fn filter_license_type(
        mut self,
        value: crate::datadogV2::model::SBOMComponentLicenseType,
    ) -> Self {
        self.filter_license_type = Some(value);
        self
    }
}

/// ListScannedAssetsMetadataOptionalParams is a struct for passing parameters to the method [`VulnerabilitiesAPI::list_scanned_assets_metadata`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListScannedAssetsMetadataOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub page_token: Option<String>,
    /// The page number to be retrieved. It should be equal to or greater than 1.
    pub page_number: Option<i64>,
    /// The type of the scanned asset.
    pub filter_asset_type: Option<crate::datadogV2::model::CloudAssetType>,
    /// The name of the scanned asset.
    pub filter_asset_name: Option<String>,
    /// The origin of last success scan.
    pub filter_last_success_origin: Option<String>,
    /// The environment of last success scan.
    pub filter_last_success_env: Option<String>,
}

impl ListScannedAssetsMetadataOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub fn page_token(mut self, value: String) -> Self {
        self.page_token = Some(value);
        self
    }
    /// The page number to be retrieved. It should be equal to or greater than 1.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// The type of the scanned asset.
    pub fn filter_asset_type(mut self, value: crate::datadogV2::model::CloudAssetType) -> Self {
        self.filter_asset_type = Some(value);
        self
    }
    /// The name of the scanned asset.
    pub fn filter_asset_name(mut self, value: String) -> Self {
        self.filter_asset_name = Some(value);
        self
    }
    /// The origin of last success scan.
    pub fn filter_last_success_origin(mut self, value: String) -> Self {
        self.filter_last_success_origin = Some(value);
        self
    }
    /// The environment of last success scan.
    pub fn filter_last_success_env(mut self, value: String) -> Self {
        self.filter_last_success_env = Some(value);
        self
    }
}

/// ListVulnerabilitiesOptionalParams is a struct for passing parameters to the method [`VulnerabilitiesAPI::list_vulnerabilities`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListVulnerabilitiesOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub page_token: Option<String>,
    /// The page number to be retrieved. It should be equal or greater than `1`
    pub page_number: Option<i64>,
    /// Filter by vulnerability type.
    pub filter_type: Option<crate::datadogV2::model::VulnerabilityType>,
    /// Filter by vulnerability base (i.e. from the original advisory) severity score.
    pub filter_cvss_base_score_op: Option<f64>,
    /// Filter by vulnerability base severity.
    pub filter_cvss_base_severity: Option<crate::datadogV2::model::VulnerabilitySeverity>,
    /// Filter by vulnerability base CVSS vector.
    pub filter_cvss_base_vector: Option<String>,
    /// Filter by vulnerability Datadog severity score.
    pub filter_cvss_datadog_score_op: Option<f64>,
    /// Filter by vulnerability Datadog severity.
    pub filter_cvss_datadog_severity: Option<crate::datadogV2::model::VulnerabilitySeverity>,
    /// Filter by vulnerability Datadog CVSS vector.
    pub filter_cvss_datadog_vector: Option<String>,
    /// Filter by the status of the vulnerability.
    pub filter_status: Option<crate::datadogV2::model::VulnerabilityStatus>,
    /// Filter by the tool of the vulnerability.
    pub filter_tool: Option<crate::datadogV2::model::VulnerabilityTool>,
    /// Filter by library name.
    pub filter_library_name: Option<String>,
    /// Filter by library version.
    pub filter_library_version: Option<String>,
    /// Filter by advisory ID.
    pub filter_advisory_id: Option<String>,
    /// Filter by exploitation probability.
    pub filter_risks_exploitation_probability: Option<bool>,
    /// Filter by POC exploit availability.
    pub filter_risks_poc_exploit_available: Option<bool>,
    /// Filter by public exploit availability.
    pub filter_risks_exploit_available: Option<bool>,
    /// Filter by vulnerability [EPSS](<https://www.first.org/epss/>) severity score.
    pub filter_risks_epss_score_op: Option<f64>,
    /// Filter by vulnerability [EPSS](<https://www.first.org/epss/>) severity.
    pub filter_risks_epss_severity: Option<crate::datadogV2::model::VulnerabilitySeverity>,
    /// Filter by language.
    pub filter_language: Option<String>,
    /// Filter by ecosystem.
    pub filter_ecosystem: Option<crate::datadogV2::model::VulnerabilityEcosystem>,
    /// Filter by vulnerability location.
    pub filter_code_location_location: Option<String>,
    /// Filter by vulnerability file path.
    pub filter_code_location_file_path: Option<String>,
    /// Filter by method.
    pub filter_code_location_method: Option<String>,
    /// Filter by fix availability.
    pub filter_fix_available: Option<bool>,
    /// Filter by vulnerability `repo_digest` (when the vulnerability is related to `Image` asset).
    pub filter_repo_digests: Option<String>,
    /// Filter by origin.
    pub filter_origin: Option<String>,
    /// Filter for whether the vulnerability affects a running kernel (for vulnerabilities related to a `Host` asset).
    pub filter_running_kernel: Option<bool>,
    /// Filter by asset name. This field supports the usage of wildcards (*).
    pub filter_asset_name: Option<String>,
    /// Filter by asset type.
    pub filter_asset_type: Option<crate::datadogV2::model::AssetType>,
    /// Filter by the first version of the asset this vulnerability has been detected on.
    pub filter_asset_version_first: Option<String>,
    /// Filter by the last version of the asset this vulnerability has been detected on.
    pub filter_asset_version_last: Option<String>,
    /// Filter by the repository url associated to the asset.
    pub filter_asset_repository_url: Option<String>,
    /// Filter whether the asset is in production or not.
    pub filter_asset_risks_in_production: Option<bool>,
    /// Filter whether the asset is under attack or not.
    pub filter_asset_risks_under_attack: Option<bool>,
    /// Filter whether the asset is publicly accessible or not.
    pub filter_asset_risks_is_publicly_accessible: Option<bool>,
    /// Filter whether the asset is publicly accessible or not.
    pub filter_asset_risks_has_privileged_access: Option<bool>,
    /// Filter whether the asset  has access to sensitive data or not.
    pub filter_asset_risks_has_access_to_sensitive_data: Option<bool>,
    /// Filter by asset environments.
    pub filter_asset_environments: Option<String>,
    /// Filter by asset teams.
    pub filter_asset_teams: Option<String>,
    /// Filter by asset architecture.
    pub filter_asset_arch: Option<String>,
    /// Filter by asset operating system name.
    pub filter_asset_operating_system_name: Option<String>,
    /// Filter by asset operating system version.
    pub filter_asset_operating_system_version: Option<String>,
}

impl ListVulnerabilitiesOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub fn page_token(mut self, value: String) -> Self {
        self.page_token = Some(value);
        self
    }
    /// The page number to be retrieved. It should be equal or greater than `1`
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Filter by vulnerability type.
    pub fn filter_type(mut self, value: crate::datadogV2::model::VulnerabilityType) -> Self {
        self.filter_type = Some(value);
        self
    }
    /// Filter by vulnerability base (i.e. from the original advisory) severity score.
    pub fn filter_cvss_base_score_op(mut self, value: f64) -> Self {
        self.filter_cvss_base_score_op = Some(value);
        self
    }
    /// Filter by vulnerability base severity.
    pub fn filter_cvss_base_severity(
        mut self,
        value: crate::datadogV2::model::VulnerabilitySeverity,
    ) -> Self {
        self.filter_cvss_base_severity = Some(value);
        self
    }
    /// Filter by vulnerability base CVSS vector.
    pub fn filter_cvss_base_vector(mut self, value: String) -> Self {
        self.filter_cvss_base_vector = Some(value);
        self
    }
    /// Filter by vulnerability Datadog severity score.
    pub fn filter_cvss_datadog_score_op(mut self, value: f64) -> Self {
        self.filter_cvss_datadog_score_op = Some(value);
        self
    }
    /// Filter by vulnerability Datadog severity.
    pub fn filter_cvss_datadog_severity(
        mut self,
        value: crate::datadogV2::model::VulnerabilitySeverity,
    ) -> Self {
        self.filter_cvss_datadog_severity = Some(value);
        self
    }
    /// Filter by vulnerability Datadog CVSS vector.
    pub fn filter_cvss_datadog_vector(mut self, value: String) -> Self {
        self.filter_cvss_datadog_vector = Some(value);
        self
    }
    /// Filter by the status of the vulnerability.
    pub fn filter_status(mut self, value: crate::datadogV2::model::VulnerabilityStatus) -> Self {
        self.filter_status = Some(value);
        self
    }
    /// Filter by the tool of the vulnerability.
    pub fn filter_tool(mut self, value: crate::datadogV2::model::VulnerabilityTool) -> Self {
        self.filter_tool = Some(value);
        self
    }
    /// Filter by library name.
    pub fn filter_library_name(mut self, value: String) -> Self {
        self.filter_library_name = Some(value);
        self
    }
    /// Filter by library version.
    pub fn filter_library_version(mut self, value: String) -> Self {
        self.filter_library_version = Some(value);
        self
    }
    /// Filter by advisory ID.
    pub fn filter_advisory_id(mut self, value: String) -> Self {
        self.filter_advisory_id = Some(value);
        self
    }
    /// Filter by exploitation probability.
    pub fn filter_risks_exploitation_probability(mut self, value: bool) -> Self {
        self.filter_risks_exploitation_probability = Some(value);
        self
    }
    /// Filter by POC exploit availability.
    pub fn filter_risks_poc_exploit_available(mut self, value: bool) -> Self {
        self.filter_risks_poc_exploit_available = Some(value);
        self
    }
    /// Filter by public exploit availability.
    pub fn filter_risks_exploit_available(mut self, value: bool) -> Self {
        self.filter_risks_exploit_available = Some(value);
        self
    }
    /// Filter by vulnerability [EPSS](<https://www.first.org/epss/>) severity score.
    pub fn filter_risks_epss_score_op(mut self, value: f64) -> Self {
        self.filter_risks_epss_score_op = Some(value);
        self
    }
    /// Filter by vulnerability [EPSS](<https://www.first.org/epss/>) severity.
    pub fn filter_risks_epss_severity(
        mut self,
        value: crate::datadogV2::model::VulnerabilitySeverity,
    ) -> Self {
        self.filter_risks_epss_severity = Some(value);
        self
    }
    /// Filter by language.
    pub fn filter_language(mut self, value: String) -> Self {
        self.filter_language = Some(value);
        self
    }
    /// Filter by ecosystem.
    pub fn filter_ecosystem(
        mut self,
        value: crate::datadogV2::model::VulnerabilityEcosystem,
    ) -> Self {
        self.filter_ecosystem = Some(value);
        self
    }
    /// Filter by vulnerability location.
    pub fn filter_code_location_location(mut self, value: String) -> Self {
        self.filter_code_location_location = Some(value);
        self
    }
    /// Filter by vulnerability file path.
    pub fn filter_code_location_file_path(mut self, value: String) -> Self {
        self.filter_code_location_file_path = Some(value);
        self
    }
    /// Filter by method.
    pub fn filter_code_location_method(mut self, value: String) -> Self {
        self.filter_code_location_method = Some(value);
        self
    }
    /// Filter by fix availability.
    pub fn filter_fix_available(mut self, value: bool) -> Self {
        self.filter_fix_available = Some(value);
        self
    }
    /// Filter by vulnerability `repo_digest` (when the vulnerability is related to `Image` asset).
    pub fn filter_repo_digests(mut self, value: String) -> Self {
        self.filter_repo_digests = Some(value);
        self
    }
    /// Filter by origin.
    pub fn filter_origin(mut self, value: String) -> Self {
        self.filter_origin = Some(value);
        self
    }
    /// Filter for whether the vulnerability affects a running kernel (for vulnerabilities related to a `Host` asset).
    pub fn filter_running_kernel(mut self, value: bool) -> Self {
        self.filter_running_kernel = Some(value);
        self
    }
    /// Filter by asset name. This field supports the usage of wildcards (*).
    pub fn filter_asset_name(mut self, value: String) -> Self {
        self.filter_asset_name = Some(value);
        self
    }
    /// Filter by asset type.
    pub fn filter_asset_type(mut self, value: crate::datadogV2::model::AssetType) -> Self {
        self.filter_asset_type = Some(value);
        self
    }
    /// Filter by the first version of the asset this vulnerability has been detected on.
    pub fn filter_asset_version_first(mut self, value: String) -> Self {
        self.filter_asset_version_first = Some(value);
        self
    }
    /// Filter by the last version of the asset this vulnerability has been detected on.
    pub fn filter_asset_version_last(mut self, value: String) -> Self {
        self.filter_asset_version_last = Some(value);
        self
    }
    /// Filter by the repository url associated to the asset.
    pub fn filter_asset_repository_url(mut self, value: String) -> Self {
        self.filter_asset_repository_url = Some(value);
        self
    }
    /// Filter whether the asset is in production or not.
    pub fn filter_asset_risks_in_production(mut self, value: bool) -> Self {
        self.filter_asset_risks_in_production = Some(value);
        self
    }
    /// Filter whether the asset is under attack or not.
    pub fn filter_asset_risks_under_attack(mut self, value: bool) -> Self {
        self.filter_asset_risks_under_attack = Some(value);
        self
    }
    /// Filter whether the asset is publicly accessible or not.
    pub fn filter_asset_risks_is_publicly_accessible(mut self, value: bool) -> Self {
        self.filter_asset_risks_is_publicly_accessible = Some(value);
        self
    }
    /// Filter whether the asset is publicly accessible or not.
    pub fn filter_asset_risks_has_privileged_access(mut self, value: bool) -> Self {
        self.filter_asset_risks_has_privileged_access = Some(value);
        self
    }
    /// Filter whether the asset  has access to sensitive data or not.
    pub fn filter_asset_risks_has_access_to_sensitive_data(mut self, value: bool) -> Self {
        self.filter_asset_risks_has_access_to_sensitive_data = Some(value);
        self
    }
    /// Filter by asset environments.
    pub fn filter_asset_environments(mut self, value: String) -> Self {
        self.filter_asset_environments = Some(value);
        self
    }
    /// Filter by asset teams.
    pub fn filter_asset_teams(mut self, value: String) -> Self {
        self.filter_asset_teams = Some(value);
        self
    }
    /// Filter by asset architecture.
    pub fn filter_asset_arch(mut self, value: String) -> Self {
        self.filter_asset_arch = Some(value);
        self
    }
    /// Filter by asset operating system name.
    pub fn filter_asset_operating_system_name(mut self, value: String) -> Self {
        self.filter_asset_operating_system_name = Some(value);
        self
    }
    /// Filter by asset operating system version.
    pub fn filter_asset_operating_system_version(mut self, value: String) -> Self {
        self.filter_asset_operating_system_version = Some(value);
        self
    }
}

/// ListVulnerableAssetsOptionalParams is a struct for passing parameters to the method [`VulnerabilitiesAPI::list_vulnerable_assets`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListVulnerableAssetsOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub page_token: Option<String>,
    /// The page number to be retrieved. It should be equal or greater than `1`
    pub page_number: Option<i64>,
    /// Filter by name. This field supports the usage of wildcards (*).
    pub filter_name: Option<String>,
    /// Filter by type.
    pub filter_type: Option<crate::datadogV2::model::AssetType>,
    /// Filter by the first version of the asset since it has been vulnerable.
    pub filter_version_first: Option<String>,
    /// Filter by the last detected version of the asset.
    pub filter_version_last: Option<String>,
    /// Filter by the repository url associated to the asset.
    pub filter_repository_url: Option<String>,
    /// Filter whether the asset is in production or not.
    pub filter_risks_in_production: Option<bool>,
    /// Filter whether the asset (Service) is under attack or not.
    pub filter_risks_under_attack: Option<bool>,
    /// Filter whether the asset (Host) is publicly accessible or not.
    pub filter_risks_is_publicly_accessible: Option<bool>,
    /// Filter whether the asset (Host) has privileged access or not.
    pub filter_risks_has_privileged_access: Option<bool>,
    /// Filter whether the asset (Host)  has access to sensitive data or not.
    pub filter_risks_has_access_to_sensitive_data: Option<bool>,
    /// Filter by environment.
    pub filter_environments: Option<String>,
    /// Filter by teams.
    pub filter_teams: Option<String>,
    /// Filter by architecture.
    pub filter_arch: Option<String>,
    /// Filter by operating system name.
    pub filter_operating_system_name: Option<String>,
    /// Filter by operating system version.
    pub filter_operating_system_version: Option<String>,
}

impl ListVulnerableAssetsOptionalParams {
    /// Its value must come from the `links` section of the response of the first request. Do not manually edit it.
    pub fn page_token(mut self, value: String) -> Self {
        self.page_token = Some(value);
        self
    }
    /// The page number to be retrieved. It should be equal or greater than `1`
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Filter by name. This field supports the usage of wildcards (*).
    pub fn filter_name(mut self, value: String) -> Self {
        self.filter_name = Some(value);
        self
    }
    /// Filter by type.
    pub fn filter_type(mut self, value: crate::datadogV2::model::AssetType) -> Self {
        self.filter_type = Some(value);
        self
    }
    /// Filter by the first version of the asset since it has been vulnerable.
    pub fn filter_version_first(mut self, value: String) -> Self {
        self.filter_version_first = Some(value);
        self
    }
    /// Filter by the last detected version of the asset.
    pub fn filter_version_last(mut self, value: String) -> Self {
        self.filter_version_last = Some(value);
        self
    }
    /// Filter by the repository url associated to the asset.
    pub fn filter_repository_url(mut self, value: String) -> Self {
        self.filter_repository_url = Some(value);
        self
    }
    /// Filter whether the asset is in production or not.
    pub fn filter_risks_in_production(mut self, value: bool) -> Self {
        self.filter_risks_in_production = Some(value);
        self
    }
    /// Filter whether the asset (Service) is under attack or not.
    pub fn filter_risks_under_attack(mut self, value: bool) -> Self {
        self.filter_risks_under_attack = Some(value);
        self
    }
    /// Filter whether the asset (Host) is publicly accessible or not.
    pub fn filter_risks_is_publicly_accessible(mut self, value: bool) -> Self {
        self.filter_risks_is_publicly_accessible = Some(value);
        self
    }
    /// Filter whether the asset (Host) has privileged access or not.
    pub fn filter_risks_has_privileged_access(mut self, value: bool) -> Self {
        self.filter_risks_has_privileged_access = Some(value);
        self
    }
    /// Filter whether the asset (Host)  has access to sensitive data or not.
    pub fn filter_risks_has_access_to_sensitive_data(mut self, value: bool) -> Self {
        self.filter_risks_has_access_to_sensitive_data = Some(value);
        self
    }
    /// Filter by environment.
    pub fn filter_environments(mut self, value: String) -> Self {
        self.filter_environments = Some(value);
        self
    }
    /// Filter by teams.
    pub fn filter_teams(mut self, value: String) -> Self {
        self.filter_teams = Some(value);
        self
    }
    /// Filter by architecture.
    pub fn filter_arch(mut self, value: String) -> Self {
        self.filter_arch = Some(value);
        self
    }
    /// Filter by operating system name.
    pub fn filter_operating_system_name(mut self, value: String) -> Self {
        self.filter_operating_system_name = Some(value);
        self
    }
    /// Filter by operating system version.
    pub fn filter_operating_system_version(mut self, value: String) -> Self {
        self.filter_operating_system_version = Some(value);
        self
    }
}

/// GetSBOMError is a struct for typed errors of method [`VulnerabilitiesAPI::get_sbom`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSBOMError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ImportSecurityVulnerabilitiesError is a struct for typed errors of method [`VulnerabilitiesAPI::import_security_vulnerabilities`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ImportSecurityVulnerabilitiesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListAssetsSBOMsError is a struct for typed errors of method [`VulnerabilitiesAPI::list_assets_sbo_ms`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListAssetsSBOMsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListScannedAssetsMetadataError is a struct for typed errors of method [`VulnerabilitiesAPI::list_scanned_assets_metadata`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListScannedAssetsMetadataError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListVulnerabilitiesError is a struct for typed errors of method [`VulnerabilitiesAPI::list_vulnerabilities`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListVulnerabilitiesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListVulnerableAssetsError is a struct for typed errors of method [`VulnerabilitiesAPI::list_vulnerable_assets`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListVulnerableAssetsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// List vulnerabilities and vulnerable assets, get SBOMs, and import vulnerabilities from third-party scanners.
#[derive(Debug, Clone)]
pub struct VulnerabilitiesAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for VulnerabilitiesAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl VulnerabilitiesAPI {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config(config: datadog::Configuration) -> Self {
        let client = datadog::build_client(&config);

        Self { config, client }
    }

    pub fn with_client_and_config(
        config: datadog::Configuration,
        client: reqwest_middleware::ClientWithMiddleware,
    ) -> Self {
        Self { config, client }
    }

    /// Get a single SBOM related to an asset by its type and name.
    pub async fn get_sbom(
        &self,
        asset_type: crate::datadogV2::model::AssetType,
        filter_asset_name: String,
        params: GetSBOMOptionalParams,
    ) -> Result<crate::datadogV2::model::GetSBOMResponse, datadog::Error<GetSBOMError>> {
        match self
            .get_sbom_with_http_info(asset_type, filter_asset_name, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a single SBOM related to an asset by its type and name.
    pub async fn get_sbom_with_http_info(
        &self,
        asset_type: crate::datadogV2::model::AssetType,
        filter_asset_name: String,
        params: GetSBOMOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::GetSBOMResponse>,
        datadog::Error<GetSBOMError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_sbom";

        // unbox and build optional parameters
        let filter_repo_digest = params.filter_repo_digest;
        let ext_format = params.ext_format;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/sboms/{asset_type}",
            local_configuration.get_operation_host(local_operation_id),
            asset_type = datadog::urlencode(asset_type.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder =
            local_req_builder.query(&[("filter[asset_name]", &filter_asset_name.to_string())]);
        if let Some(ref local_query_param) = filter_repo_digest {
            local_req_builder =
                local_req_builder.query(&[("filter[repo_digest]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = ext_format {
            local_req_builder =
                local_req_builder.query(&[("ext:format", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "security-findings",
                    option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
                )
                .as_str(),
        ) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::GetSBOMResponse>(&local_content) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetSBOMError> = serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Import security vulnerabilities from an external scanner in CycloneDX 1.5 format.
    ///
    /// The payload is validated against the CycloneDX 1.5 JSON schema and the following
    /// additional constraints:
    ///
    /// - `metadata`, `metadata.component`, and `metadata.component.name` are required.
    /// - `metadata.tools.components` must contain exactly one element with a `name` field.
    /// - `components` cannot be empty. Each component requires `bom-ref`, `type`, `name`, and `version`.
    /// - When `type` is `library`, `purl` is required and must be a valid PURL.
    /// - When `type` is `operating-system`, `name` must be one of the supported OS values:
    ///   `alma`, `alpine`, `amazon`, `azurelinux`, `bottlerocket`, `cbl-mariner`, `chainguard`,
    ///   `centos`, `debian`, `fedora`, `opensuse`, `opensuse-leap`, `opensuse-tumbleweed`,
    ///   `oracle`, `photon`, `redhat`, `rocky`, `slem`, `sles`, `ubuntu`, `wolfi`, `windows`, `macos`.
    /// - `vulnerabilities` cannot be empty. Each vulnerability requires `id`, exactly one `ratings` entry,
    ///   and at least one `affects` entry.
    /// - Each `affects[].ref` must match a `bom-ref` value in `components`.
    pub async fn import_security_vulnerabilities(
        &self,
        body: crate::datadogV2::model::CycloneDXBom,
    ) -> Result<(), datadog::Error<ImportSecurityVulnerabilitiesError>> {
        match self
            .import_security_vulnerabilities_with_http_info(body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Import security vulnerabilities from an external scanner in CycloneDX 1.5 format.
    ///
    /// The payload is validated against the CycloneDX 1.5 JSON schema and the following
    /// additional constraints:
    ///
    /// - `metadata`, `metadata.component`, and `metadata.component.name` are required.
    /// - `metadata.tools.components` must contain exactly one element with a `name` field.
    /// - `components` cannot be empty. Each component requires `bom-ref`, `type`, `name`, and `version`.
    /// - When `type` is `library`, `purl` is required and must be a valid PURL.
    /// - When `type` is `operating-system`, `name` must be one of the supported OS values:
    ///   `alma`, `alpine`, `amazon`, `azurelinux`, `bottlerocket`, `cbl-mariner`, `chainguard`,
    ///   `centos`, `debian`, `fedora`, `opensuse`, `opensuse-leap`, `opensuse-tumbleweed`,
    ///   `oracle`, `photon`, `redhat`, `rocky`, `slem`, `sles`, `ubuntu`, `wolfi`, `windows`, `macos`.
    /// - `vulnerabilities` cannot be empty. Each vulnerability requires `id`, exactly one `ratings` entry,
    ///   and at least one `affects` entry.
    /// - Each `affects[].ref` must match a `bom-ref` value in `components`.
    pub async fn import_security_vulnerabilities_with_http_info(
        &self,
        body: crate::datadogV2::model::CycloneDXBom,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<ImportSecurityVulnerabilitiesError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.import_security_vulnerabilities";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.import_security_vulnerabilities' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/vulnerabilities",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "security-findings",
                    option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
                )
                .as_str(),
        ) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            match datadog::encode_body(headers.get("Content-Encoding"), ser.into_inner()) {
                Ok(buf) => local_req_builder = local_req_builder.body(buf),
                Err(e) => return Err(datadog::Error::Io(e)),
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<ImportSecurityVulnerabilitiesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a list of assets SBOMs for an organization.
    ///
    /// The `filter[asset_type]` parameter is required for initial requests (when no `page[token]` is provided).
    /// Subsequent pages encode the asset type in the pagination token, so `filter[asset_type]` is not required
    /// for paginated requests. Mixing infrastructure asset types (`Host`, `HostImage`, `Image`, `ServerlessFunctionCode`)
    /// with code asset types (`Repository`, `Service`) in the same request is not supported and returns a 400 error.
    ///
    /// ### Pagination
    ///
    /// Please review the [Pagination section](#pagination) for the "List Vulnerabilities" endpoint.
    ///
    /// ### Filtering
    ///
    /// Please review the [Filtering section](#filtering) for the "List Vulnerabilities" endpoint.
    ///
    /// ### Metadata
    ///
    /// Please review the [Metadata section](#metadata) for the "List Vulnerabilities" endpoint.
    pub async fn list_assets_sbo_ms(
        &self,
        params: ListAssetsSBOMsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListAssetsSBOMsResponse,
        datadog::Error<ListAssetsSBOMsError>,
    > {
        match self.list_assets_sbo_ms_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a list of assets SBOMs for an organization.
    ///
    /// The `filter[asset_type]` parameter is required for initial requests (when no `page[token]` is provided).
    /// Subsequent pages encode the asset type in the pagination token, so `filter[asset_type]` is not required
    /// for paginated requests. Mixing infrastructure asset types (`Host`, `HostImage`, `Image`, `ServerlessFunctionCode`)
    /// with code asset types (`Repository`, `Service`) in the same request is not supported and returns a 400 error.
    ///
    /// ### Pagination
    ///
    /// Please review the [Pagination section](#pagination) for the "List Vulnerabilities" endpoint.
    ///
    /// ### Filtering
    ///
    /// Please review the [Filtering section](#filtering) for the "List Vulnerabilities" endpoint.
    ///
    /// ### Metadata
    ///
    /// Please review the [Metadata section](#metadata) for the "List Vulnerabilities" endpoint.
    pub async fn list_assets_sbo_ms_with_http_info(
        &self,
        params: ListAssetsSBOMsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListAssetsSBOMsResponse>,
        datadog::Error<ListAssetsSBOMsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_assets_sbo_ms";

        // unbox and build optional parameters
        let page_token = params.page_token;
        let page_number = params.page_number;
        let filter_asset_type = params.filter_asset_type;
        let filter_asset_name = params.filter_asset_name;
        let filter_package_name = params.filter_package_name;
        let filter_package_version = params.filter_package_version;
        let filter_license_name = params.filter_license_name;
        let filter_license_type = params.filter_license_type;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/sboms",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_token {
            local_req_builder =
                local_req_builder.query(&[("page[token]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_type {
            local_req_builder =
                local_req_builder.query(&[("filter[asset_type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_name {
            local_req_builder =
                local_req_builder.query(&[("filter[asset_name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_package_name {
            local_req_builder = local_req_builder
                .query(&[("filter[package_name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_package_version {
            local_req_builder = local_req_builder
                .query(&[("filter[package_version]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_license_name {
            local_req_builder = local_req_builder
                .query(&[("filter[license_name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_license_type {
            local_req_builder = local_req_builder
                .query(&[("filter[license_type]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "security-findings",
                    option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
                )
                .as_str(),
        ) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ListAssetsSBOMsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListAssetsSBOMsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a list of security scanned assets metadata for an organization.
    ///
    /// ### Pagination
    ///
    /// For the "List Vulnerabilities" endpoint, see the [Pagination section](#pagination).
    ///
    /// ### Filtering
    ///
    /// For the "List Vulnerabilities" endpoint, see the [Filtering section](#filtering).
    ///
    /// ### Metadata
    ///
    ///  For the "List Vulnerabilities" endpoint, see the [Metadata section](#metadata).
    ///
    /// ### Related endpoints
    ///
    /// This endpoint returns additional metadata for cloud resources that is not available from the standard resource endpoints. To access a richer dataset, call this endpoint together with the relevant resource endpoint(s) and merge (join) their results using the resource identifier.
    ///
    /// **Hosts**
    ///
    /// To enrich host data, join the response from the [Hosts](<https://docs.datadoghq.com/api/latest/hosts/>) endpoint with the response from the scanned-assets-metadata endpoint on the following key fields:
    ///
    /// | ENDPOINT | JOIN KEY | TYPE |
    /// | --- | --- | --- |
    /// | [/api/v1/hosts](<https://docs.datadoghq.com/api/latest/hosts/>) | host_list.host_name | string |
    /// | /api/v2/security/scanned-assets-metadata | data.attributes.asset.name | string |
    ///
    /// **Host Images**
    ///
    /// To enrich host image data, join the response from the [Hosts](<https://docs.datadoghq.com/api/latest/hosts/>) endpoint with the response from the scanned-assets-metadata endpoint on the following key fields:
    ///
    /// | ENDPOINT | JOIN KEY | TYPE |
    /// | --- | --- | --- |
    /// | [/api/v1/hosts](<https://docs.datadoghq.com/api/latest/hosts/>) | host_list.tags_by_source["Amazon Web Services"]["image"] | string |
    /// | /api/v2/security/scanned-assets-metadata | data.attributes.asset.name | string |
    ///
    /// **Container Images**
    ///
    /// To enrich container image data, join the response from the [Container Images](<https://docs.datadoghq.com/api/latest/container-images/>) endpoint with the response from the scanned-assets-metadata endpoint on the following key fields:
    ///
    /// | ENDPOINT | JOIN KEY | TYPE |
    /// | --- | --- | --- |
    /// | [/api/v2/container_images](<https://docs.datadoghq.com/api/latest/container-images/>) | `data.attributes.name`@`data.attributes.repo_digest` | string |
    /// | /api/v2/security/scanned-assets-metadata | data.attributes.asset.name | string |
    pub async fn list_scanned_assets_metadata(
        &self,
        params: ListScannedAssetsMetadataOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ScannedAssetsMetadata,
        datadog::Error<ListScannedAssetsMetadataError>,
    > {
        match self
            .list_scanned_assets_metadata_with_http_info(params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a list of security scanned assets metadata for an organization.
    ///
    /// ### Pagination
    ///
    /// For the "List Vulnerabilities" endpoint, see the [Pagination section](#pagination).
    ///
    /// ### Filtering
    ///
    /// For the "List Vulnerabilities" endpoint, see the [Filtering section](#filtering).
    ///
    /// ### Metadata
    ///
    ///  For the "List Vulnerabilities" endpoint, see the [Metadata section](#metadata).
    ///
    /// ### Related endpoints
    ///
    /// This endpoint returns additional metadata for cloud resources that is not available from the standard resource endpoints. To access a richer dataset, call this endpoint together with the relevant resource endpoint(s) and merge (join) their results using the resource identifier.
    ///
    /// **Hosts**
    ///
    /// To enrich host data, join the response from the [Hosts](<https://docs.datadoghq.com/api/latest/hosts/>) endpoint with the response from the scanned-assets-metadata endpoint on the following key fields:
    ///
    /// | ENDPOINT | JOIN KEY | TYPE |
    /// | --- | --- | --- |
    /// | [/api/v1/hosts](<https://docs.datadoghq.com/api/latest/hosts/>) | host_list.host_name | string |
    /// | /api/v2/security/scanned-assets-metadata | data.attributes.asset.name | string |
    ///
    /// **Host Images**
    ///
    /// To enrich host image data, join the response from the [Hosts](<https://docs.datadoghq.com/api/latest/hosts/>) endpoint with the response from the scanned-assets-metadata endpoint on the following key fields:
    ///
    /// | ENDPOINT | JOIN KEY | TYPE |
    /// | --- | --- | --- |
    /// | [/api/v1/hosts](<https://docs.datadoghq.com/api/latest/hosts/>) | host_list.tags_by_source["Amazon Web Services"]["image"] | string |
    /// | /api/v2/security/scanned-assets-metadata | data.attributes.asset.name | string |
    ///
    /// **Container Images**
    ///
    /// To enrich container image data, join the response from the [Container Images](<https://docs.datadoghq.com/api/latest/container-images/>) endpoint with the response from the scanned-assets-metadata endpoint on the following key fields:
    ///
    /// | ENDPOINT | JOIN KEY | TYPE |
    /// | --- | --- | --- |
    /// | [/api/v2/container_images](<https://docs.datadoghq.com/api/latest/container-images/>) | `data.attributes.name`@`data.attributes.repo_digest` | string |
    /// | /api/v2/security/scanned-assets-metadata | data.attributes.asset.name | string |
    pub async fn list_scanned_assets_metadata_with_http_info(
        &self,
        params: ListScannedAssetsMetadataOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ScannedAssetsMetadata>,
        datadog::Error<ListScannedAssetsMetadataError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_scanned_assets_metadata";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_scanned_assets_metadata' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_token = params.page_token;
        let page_number = params.page_number;
        let filter_asset_type = params.filter_asset_type;
        let filter_asset_name = params.filter_asset_name;
        let filter_last_success_origin = params.filter_last_success_origin;
        let filter_last_success_env = params.filter_last_success_env;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/scanned-assets-metadata",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_token {
            local_req_builder =
                local_req_builder.query(&[("page[token]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_type {
            local_req_builder =
                local_req_builder.query(&[("filter[asset.type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_name {
            local_req_builder =
                local_req_builder.query(&[("filter[asset.name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_last_success_origin {
            local_req_builder = local_req_builder.query(&[(
                "filter[last_success.origin]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_last_success_env {
            local_req_builder = local_req_builder
                .query(&[("filter[last_success.env]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "security-findings",
                    option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
                )
                .as_str(),
        ) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ScannedAssetsMetadata>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListScannedAssetsMetadataError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a list of vulnerabilities.
    ///
    /// ### Pagination
    ///
    /// Pagination is enabled by default in both `vulnerabilities` and `assets`. The size of the page varies depending on the endpoint and cannot be modified. To automate the request of the next page, you can use the links section in the response.
    ///
    /// This endpoint will return paginated responses. The pages are stored in the links section of the response:
    ///
    /// ```JSON
    /// {
    ///   "data": [...],
    ///   "meta": {...},
    ///   "links": {
    ///     "self": "<https://.../api/v2/security/vulnerabilities",>
    ///     "first": "<https://.../api/v2/security/vulnerabilities?page[number]=1&page[token]=abc",>
    ///     "last": "<https://.../api/v2/security/vulnerabilities?page[number]=43&page[token]=abc",>
    ///     "next": "<https://.../api/v2/security/vulnerabilities?page[number]=2&page[token]=abc">
    ///   }
    /// }
    /// ```
    ///
    ///
    /// - `links.previous` is empty if the first page is requested.
    /// - `links.next` is empty if the last page is requested.
    ///
    /// #### Token
    ///
    /// Vulnerabilities can be created, updated or deleted at any point in time.
    ///
    /// Upon the first request, a token is created to ensure consistency across subsequent paginated requests.
    ///
    /// A token is valid only for 24 hours.
    ///
    /// #### First request
    ///
    /// We consider a request to be the first request when there is no `page[token]` parameter.
    ///
    /// The response of this first request contains the newly created token in the `links` section.
    ///
    /// This token can then be used in the subsequent paginated requests.
    ///
    /// *Note: The first request may take longer to complete than subsequent requests.*
    ///
    /// #### Subsequent requests
    ///
    /// Any request containing valid `page[token]` and `page[number]` parameters will be considered a subsequent request.
    ///
    /// If the `token` is invalid, a `404` response will be returned.
    ///
    /// If the page `number` is invalid, a `400` response will be returned.
    ///
    /// The returned `token` is valid for all requests in the pagination sequence. To send paginated requests in parallel, reuse the same `token` and change only the `page[number]` parameter.
    ///
    /// ### Filtering
    ///
    /// The request can include some filter parameters to filter the data to be retrieved. The format of the filter parameters follows the [JSON:API format](<https://jsonapi.org/format/#fetching-filtering>): `filter[$prop_name]`, where `prop_name` is the property name in the entity being filtered by.
    ///
    /// All filters can include multiple values, where data will be filtered with an OR clause: `filter[title]=Title1,Title2` will filter all vulnerabilities where title is equal to `Title1` OR `Title2`.
    ///
    /// String filters are case sensitive.
    ///
    /// Boolean filters accept `true` or `false` as values.
    ///
    /// Number filters must include an operator as a second filter input: `filter[$prop_name][$operator]`. For example, for the vulnerabilities endpoint: `filter[cvss.base.score][lte]=8`.
    ///
    /// Available operators are: `eq` (==), `lt` (<), `lte` (<=), `gt` (>) and `gte` (>=).
    ///
    /// ### Metadata
    ///
    /// Following [JSON:API format](<https://jsonapi.org/format/#document-meta>), object including non-standard meta-information.
    ///
    /// This endpoint includes the meta member in the response. For more details on each of the properties included in this section, check the endpoints response tables.
    ///
    /// ```JSON
    /// {
    ///   "data": [...],
    ///   "meta": {
    ///     "total": 1500,
    ///     "count": 18732,
    ///     "token": "some_token"
    ///   },
    ///   "links": {...}
    /// }
    /// ```
    /// ### Extensions
    ///
    /// Requests may include extensions to modify the behavior of the requested endpoint. The filter parameters follow the [JSON:API format](<https://jsonapi.org/extensions/#extensions>) format: `ext:$extension_name`, where `extension_name` is the name of the modifier that is being applied.
    ///
    /// Extensions can only include one value: `ext:modifier=value`.
    pub async fn list_vulnerabilities(
        &self,
        params: ListVulnerabilitiesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListVulnerabilitiesResponse,
        datadog::Error<ListVulnerabilitiesError>,
    > {
        match self.list_vulnerabilities_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a list of vulnerabilities.
    ///
    /// ### Pagination
    ///
    /// Pagination is enabled by default in both `vulnerabilities` and `assets`. The size of the page varies depending on the endpoint and cannot be modified. To automate the request of the next page, you can use the links section in the response.
    ///
    /// This endpoint will return paginated responses. The pages are stored in the links section of the response:
    ///
    /// ```JSON
    /// {
    ///   "data": [...],
    ///   "meta": {...},
    ///   "links": {
    ///     "self": "<https://.../api/v2/security/vulnerabilities",>
    ///     "first": "<https://.../api/v2/security/vulnerabilities?page[number]=1&page[token]=abc",>
    ///     "last": "<https://.../api/v2/security/vulnerabilities?page[number]=43&page[token]=abc",>
    ///     "next": "<https://.../api/v2/security/vulnerabilities?page[number]=2&page[token]=abc">
    ///   }
    /// }
    /// ```
    ///
    ///
    /// - `links.previous` is empty if the first page is requested.
    /// - `links.next` is empty if the last page is requested.
    ///
    /// #### Token
    ///
    /// Vulnerabilities can be created, updated or deleted at any point in time.
    ///
    /// Upon the first request, a token is created to ensure consistency across subsequent paginated requests.
    ///
    /// A token is valid only for 24 hours.
    ///
    /// #### First request
    ///
    /// We consider a request to be the first request when there is no `page[token]` parameter.
    ///
    /// The response of this first request contains the newly created token in the `links` section.
    ///
    /// This token can then be used in the subsequent paginated requests.
    ///
    /// *Note: The first request may take longer to complete than subsequent requests.*
    ///
    /// #### Subsequent requests
    ///
    /// Any request containing valid `page[token]` and `page[number]` parameters will be considered a subsequent request.
    ///
    /// If the `token` is invalid, a `404` response will be returned.
    ///
    /// If the page `number` is invalid, a `400` response will be returned.
    ///
    /// The returned `token` is valid for all requests in the pagination sequence. To send paginated requests in parallel, reuse the same `token` and change only the `page[number]` parameter.
    ///
    /// ### Filtering
    ///
    /// The request can include some filter parameters to filter the data to be retrieved. The format of the filter parameters follows the [JSON:API format](<https://jsonapi.org/format/#fetching-filtering>): `filter[$prop_name]`, where `prop_name` is the property name in the entity being filtered by.
    ///
    /// All filters can include multiple values, where data will be filtered with an OR clause: `filter[title]=Title1,Title2` will filter all vulnerabilities where title is equal to `Title1` OR `Title2`.
    ///
    /// String filters are case sensitive.
    ///
    /// Boolean filters accept `true` or `false` as values.
    ///
    /// Number filters must include an operator as a second filter input: `filter[$prop_name][$operator]`. For example, for the vulnerabilities endpoint: `filter[cvss.base.score][lte]=8`.
    ///
    /// Available operators are: `eq` (==), `lt` (<), `lte` (<=), `gt` (>) and `gte` (>=).
    ///
    /// ### Metadata
    ///
    /// Following [JSON:API format](<https://jsonapi.org/format/#document-meta>), object including non-standard meta-information.
    ///
    /// This endpoint includes the meta member in the response. For more details on each of the properties included in this section, check the endpoints response tables.
    ///
    /// ```JSON
    /// {
    ///   "data": [...],
    ///   "meta": {
    ///     "total": 1500,
    ///     "count": 18732,
    ///     "token": "some_token"
    ///   },
    ///   "links": {...}
    /// }
    /// ```
    /// ### Extensions
    ///
    /// Requests may include extensions to modify the behavior of the requested endpoint. The filter parameters follow the [JSON:API format](<https://jsonapi.org/extensions/#extensions>) format: `ext:$extension_name`, where `extension_name` is the name of the modifier that is being applied.
    ///
    /// Extensions can only include one value: `ext:modifier=value`.
    pub async fn list_vulnerabilities_with_http_info(
        &self,
        params: ListVulnerabilitiesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListVulnerabilitiesResponse>,
        datadog::Error<ListVulnerabilitiesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_vulnerabilities";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_vulnerabilities' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_token = params.page_token;
        let page_number = params.page_number;
        let filter_type = params.filter_type;
        let filter_cvss_base_score_op = params.filter_cvss_base_score_op;
        let filter_cvss_base_severity = params.filter_cvss_base_severity;
        let filter_cvss_base_vector = params.filter_cvss_base_vector;
        let filter_cvss_datadog_score_op = params.filter_cvss_datadog_score_op;
        let filter_cvss_datadog_severity = params.filter_cvss_datadog_severity;
        let filter_cvss_datadog_vector = params.filter_cvss_datadog_vector;
        let filter_status = params.filter_status;
        let filter_tool = params.filter_tool;
        let filter_library_name = params.filter_library_name;
        let filter_library_version = params.filter_library_version;
        let filter_advisory_id = params.filter_advisory_id;
        let filter_risks_exploitation_probability = params.filter_risks_exploitation_probability;
        let filter_risks_poc_exploit_available = params.filter_risks_poc_exploit_available;
        let filter_risks_exploit_available = params.filter_risks_exploit_available;
        let filter_risks_epss_score_op = params.filter_risks_epss_score_op;
        let filter_risks_epss_severity = params.filter_risks_epss_severity;
        let filter_language = params.filter_language;
        let filter_ecosystem = params.filter_ecosystem;
        let filter_code_location_location = params.filter_code_location_location;
        let filter_code_location_file_path = params.filter_code_location_file_path;
        let filter_code_location_method = params.filter_code_location_method;
        let filter_fix_available = params.filter_fix_available;
        let filter_repo_digests = params.filter_repo_digests;
        let filter_origin = params.filter_origin;
        let filter_running_kernel = params.filter_running_kernel;
        let filter_asset_name = params.filter_asset_name;
        let filter_asset_type = params.filter_asset_type;
        let filter_asset_version_first = params.filter_asset_version_first;
        let filter_asset_version_last = params.filter_asset_version_last;
        let filter_asset_repository_url = params.filter_asset_repository_url;
        let filter_asset_risks_in_production = params.filter_asset_risks_in_production;
        let filter_asset_risks_under_attack = params.filter_asset_risks_under_attack;
        let filter_asset_risks_is_publicly_accessible =
            params.filter_asset_risks_is_publicly_accessible;
        let filter_asset_risks_has_privileged_access =
            params.filter_asset_risks_has_privileged_access;
        let filter_asset_risks_has_access_to_sensitive_data =
            params.filter_asset_risks_has_access_to_sensitive_data;
        let filter_asset_environments = params.filter_asset_environments;
        let filter_asset_teams = params.filter_asset_teams;
        let filter_asset_arch = params.filter_asset_arch;
        let filter_asset_operating_system_name = params.filter_asset_operating_system_name;
        let filter_asset_operating_system_version = params.filter_asset_operating_system_version;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/vulnerabilities",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_token {
            local_req_builder =
                local_req_builder.query(&[("page[token]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_type {
            local_req_builder =
                local_req_builder.query(&[("filter[type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_cvss_base_score_op {
            local_req_builder = local_req_builder.query(&[(
                "filter[cvss.base.score][`$op`]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_cvss_base_severity {
            local_req_builder = local_req_builder
                .query(&[("filter[cvss.base.severity]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_cvss_base_vector {
            local_req_builder = local_req_builder
                .query(&[("filter[cvss.base.vector]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_cvss_datadog_score_op {
            local_req_builder = local_req_builder.query(&[(
                "filter[cvss.datadog.score][`$op`]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_cvss_datadog_severity {
            local_req_builder = local_req_builder.query(&[(
                "filter[cvss.datadog.severity]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_cvss_datadog_vector {
            local_req_builder = local_req_builder.query(&[(
                "filter[cvss.datadog.vector]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_status {
            local_req_builder =
                local_req_builder.query(&[("filter[status]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_tool {
            local_req_builder =
                local_req_builder.query(&[("filter[tool]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_library_name {
            local_req_builder = local_req_builder
                .query(&[("filter[library.name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_library_version {
            local_req_builder = local_req_builder
                .query(&[("filter[library.version]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_advisory_id {
            local_req_builder =
                local_req_builder.query(&[("filter[advisory.id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_risks_exploitation_probability {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.exploitation_probability]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_risks_poc_exploit_available {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.poc_exploit_available]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_risks_exploit_available {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.exploit_available]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_risks_epss_score_op {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.epss.score][`$op`]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_risks_epss_severity {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.epss.severity]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_language {
            local_req_builder =
                local_req_builder.query(&[("filter[language]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_ecosystem {
            local_req_builder =
                local_req_builder.query(&[("filter[ecosystem]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_code_location_location {
            local_req_builder = local_req_builder.query(&[(
                "filter[code_location.location]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_code_location_file_path {
            local_req_builder = local_req_builder.query(&[(
                "filter[code_location.file_path]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_code_location_method {
            local_req_builder = local_req_builder.query(&[(
                "filter[code_location.method]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_fix_available {
            local_req_builder = local_req_builder
                .query(&[("filter[fix_available]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_repo_digests {
            local_req_builder = local_req_builder
                .query(&[("filter[repo_digests]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_origin {
            local_req_builder =
                local_req_builder.query(&[("filter[origin]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_running_kernel {
            local_req_builder = local_req_builder
                .query(&[("filter[running_kernel]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_name {
            local_req_builder =
                local_req_builder.query(&[("filter[asset.name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_type {
            local_req_builder =
                local_req_builder.query(&[("filter[asset.type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_version_first {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.version.first]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_version_last {
            local_req_builder = local_req_builder
                .query(&[("filter[asset.version.last]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_repository_url {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.repository_url]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_risks_in_production {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.risks.in_production]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_risks_under_attack {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.risks.under_attack]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_risks_is_publicly_accessible {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.risks.is_publicly_accessible]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_risks_has_privileged_access {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.risks.has_privileged_access]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_risks_has_access_to_sensitive_data {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.risks.has_access_to_sensitive_data]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_environments {
            local_req_builder = local_req_builder
                .query(&[("filter[asset.environments]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_teams {
            local_req_builder =
                local_req_builder.query(&[("filter[asset.teams]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_arch {
            local_req_builder =
                local_req_builder.query(&[("filter[asset.arch]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_asset_operating_system_name {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.operating_system.name]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_asset_operating_system_version {
            local_req_builder = local_req_builder.query(&[(
                "filter[asset.operating_system.version]",
                &local_query_param.to_string(),
            )]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "security-findings",
                    option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
                )
                .as_str(),
        ) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ListVulnerabilitiesResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListVulnerabilitiesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a list of vulnerable assets.
    ///
    /// ### Pagination
    ///
    /// Please review the [Pagination section for the "List Vulnerabilities"](#pagination) endpoint.
    ///
    /// ### Filtering
    ///
    /// Please review the [Filtering section for the "List Vulnerabilities"](#filtering) endpoint.
    ///
    /// ### Metadata
    ///
    /// Please review the [Metadata section for the "List Vulnerabilities"](#metadata) endpoint.
    pub async fn list_vulnerable_assets(
        &self,
        params: ListVulnerableAssetsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ListVulnerableAssetsResponse,
        datadog::Error<ListVulnerableAssetsError>,
    > {
        match self.list_vulnerable_assets_with_http_info(params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get a list of vulnerable assets.
    ///
    /// ### Pagination
    ///
    /// Please review the [Pagination section for the "List Vulnerabilities"](#pagination) endpoint.
    ///
    /// ### Filtering
    ///
    /// Please review the [Filtering section for the "List Vulnerabilities"](#filtering) endpoint.
    ///
    /// ### Metadata
    ///
    /// Please review the [Metadata section for the "List Vulnerabilities"](#metadata) endpoint.
    pub async fn list_vulnerable_assets_with_http_info(
        &self,
        params: ListVulnerableAssetsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ListVulnerableAssetsResponse>,
        datadog::Error<ListVulnerableAssetsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_vulnerable_assets";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_vulnerable_assets' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_token = params.page_token;
        let page_number = params.page_number;
        let filter_name = params.filter_name;
        let filter_type = params.filter_type;
        let filter_version_first = params.filter_version_first;
        let filter_version_last = params.filter_version_last;
        let filter_repository_url = params.filter_repository_url;
        let filter_risks_in_production = params.filter_risks_in_production;
        let filter_risks_under_attack = params.filter_risks_under_attack;
        let filter_risks_is_publicly_accessible = params.filter_risks_is_publicly_accessible;
        let filter_risks_has_privileged_access = params.filter_risks_has_privileged_access;
        let filter_risks_has_access_to_sensitive_data =
            params.filter_risks_has_access_to_sensitive_data;
        let filter_environments = params.filter_environments;
        let filter_teams = params.filter_teams;
        let filter_arch = params.filter_arch;
        let filter_operating_system_name = params.filter_operating_system_name;
        let filter_operating_system_version = params.filter_operating_system_version;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/vulnerable-assets",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_token {
            local_req_builder =
                local_req_builder.query(&[("page[token]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_name {
            local_req_builder =
                local_req_builder.query(&[("filter[name]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_type {
            local_req_builder =
                local_req_builder.query(&[("filter[type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_version_first {
            local_req_builder = local_req_builder
                .query(&[("filter[version.first]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_version_last {
            local_req_builder = local_req_builder
                .query(&[("filter[version.last]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_repository_url {
            local_req_builder = local_req_builder
                .query(&[("filter[repository_url]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_risks_in_production {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.in_production]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_risks_under_attack {
            local_req_builder = local_req_builder
                .query(&[("filter[risks.under_attack]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_risks_is_publicly_accessible {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.is_publicly_accessible]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_risks_has_privileged_access {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.has_privileged_access]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_risks_has_access_to_sensitive_data {
            local_req_builder = local_req_builder.query(&[(
                "filter[risks.has_access_to_sensitive_data]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_environments {
            local_req_builder = local_req_builder
                .query(&[("filter[environments]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_teams {
            local_req_builder =
                local_req_builder.query(&[("filter[teams]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_arch {
            local_req_builder =
                local_req_builder.query(&[("filter[arch]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_operating_system_name {
            local_req_builder = local_req_builder.query(&[(
                "filter[operating_system.name]",
                &local_query_param.to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_operating_system_version {
            local_req_builder = local_req_builder.query(&[(
                "filter[operating_system.version]",
                &local_query_param.to_string(),
            )]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "security-findings",
                    option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
                )
                .as_str(),
        ) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ListVulnerableAssetsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListVulnerableAssetsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }
}
