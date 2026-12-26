// List violations of an On-Call configuration policy returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_on_call::ListOnCallConfigurationPolicyViolationsOptionalParams;
use datadog_api_client::datadogV2::api_on_call::OnCallAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.list_on_call_configuration_policy_violations", true);
    let api = OnCallAPI::with_config(configuration);
    let resp = api
        .list_on_call_configuration_policy_violations(
            "3f2c9c3e-5f5b-4c8f-9a5e-2f0e7b0d1a11".to_string(),
            ListOnCallConfigurationPolicyViolationsOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
