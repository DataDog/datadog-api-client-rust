// Get an On-Call configuration policy returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_on_call::GetOnCallConfigurationPolicyOptionalParams;
use datadog_api_client::datadogV2::api_on_call::OnCallAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_on_call_configuration_policy", true);
    let api = OnCallAPI::with_config(configuration);
    let resp = api
        .get_on_call_configuration_policy(
            "3f2c9c3e-5f5b-4c8f-9a5e-2f0e7b0d1a11".to_string(),
            GetOnCallConfigurationPolicyOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
