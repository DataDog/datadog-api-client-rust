// Validate an IaC custom rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_code_security::CodeSecurityAPI;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRulePlatform;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleValidationRequest;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleValidationRequestAttributes;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleValidationRequestData;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleValidationRequestType;

#[tokio::main]
async fn main() {
    let body = SecurityIaCCustomRuleValidationRequest::new(
        SecurityIaCCustomRuleValidationRequestData::new(
            SecurityIaCCustomRuleValidationRequestAttributes::new(
                SecurityIaCCustomRulePlatform::TERRAFORM,
                r#"package datadog

DatadogPolicy contains result if {
	some i, doc in input.document
	some type, resources in doc.resource
	some name, resource in resources
	type == "aws_s3_bucket"
	not resource.server_side_encryption_configuration
	result := {
		"documentId": doc.id,
		"resourceType": type,
		"resourceName": name,
		"searchKey": sprintf("resource.%s.%s", [type, name]),
	}
}"#
                .to_string(),
            )
            .sample_file(
                r#"resource "aws_s3_bucket" "my_bucket" {
  bucket = "my-bucket"
}"#
                .to_string(),
            ),
            SecurityIaCCustomRuleValidationRequestType::IAC_CUSTOM_RULE_VALIDATION_REQUEST,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.validate_security_ia_c_custom_rule", true);
    let api = CodeSecurityAPI::with_config(configuration);
    let resp = api.validate_security_ia_c_custom_rule(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
