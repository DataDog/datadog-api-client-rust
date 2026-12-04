// Delete an IaC custom rule returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_code_security::CodeSecurityAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_security_ia_c_custom_rule", true);
    let api = CodeSecurityAPI::with_config(configuration);
    let resp = api
        .delete_security_ia_c_custom_rule("rule_id".to_string())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
