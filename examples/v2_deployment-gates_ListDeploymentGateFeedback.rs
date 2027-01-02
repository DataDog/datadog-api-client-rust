// List deployment gate feedback returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_deployment_gates::DeploymentGatesAPI;
use datadog_api_client::datadogV2::api_deployment_gates::ListDeploymentGateFeedbackOptionalParams;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_deployment_gate_feedback", true);
    let api = DeploymentGatesAPI::with_config(configuration);
    let resp = api
        .list_deployment_gate_feedback(
            Uuid::parse_str("1b8b7a52-5f2e-4b55-9d2a-6c7f9e8a1d01").expect("invalid UUID"),
            ListDeploymentGateFeedbackOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
