// List configuration policies a user violates returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_on_call::ListOnCallUserConfigurationPolicyViolationsOptionalParams;
use datadog_api_client::datadogV2::api_on_call::OnCallAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled(
        "v2.list_on_call_user_configuration_policy_violations",
        true,
    );
    let api = OnCallAPI::with_config(configuration);
    let resp = api
        .list_on_call_user_configuration_policy_violations(
            "00000000-0000-0000-0000-000000000000".to_string(),
            ListOnCallUserConfigurationPolicyViolationsOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
