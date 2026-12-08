// Search remediation groups filtered by host and container vulnerabilities
// returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_security_monitoring::SearchRemediationGroupsOptionalParams;
use datadog_api_client::datadogV2::api_security_monitoring::SecurityMonitoringAPI;
use datadog_api_client::datadogV2::model::RemediationGroupFindingType;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.search_remediation_groups", true);
    let api = SecurityMonitoringAPI::with_config(configuration);
    let resp = api
        .search_remediation_groups(
            SearchRemediationGroupsOptionalParams::default().filter_finding_type(vec![
                RemediationGroupFindingType::HOST_AND_CONTAINER_VULNERABILITY,
            ]),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
