// Update an IaC custom rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_code_security::CodeSecurityAPI;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleCategory;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRulePlatform;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleSeverity;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleType;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleUpdateAttributes;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleUpdateData;
use datadog_api_client::datadogV2::model::SecurityIaCCustomRuleUpdateRequest;

#[tokio::main]
async fn main() {
    let body = SecurityIaCCustomRuleUpdateRequest::new(SecurityIaCCustomRuleUpdateData::new(
        SecurityIaCCustomRuleUpdateAttributes::new()
            .category(SecurityIaCCustomRuleCategory::ENCRYPTION)
            .cwe_id("CWE-311".to_string())
            .description("S3 buckets must encrypt data at rest.".to_string())
            .is_published(true)
            .name("S3 bucket without encryption".to_string())
            .platform(SecurityIaCCustomRulePlatform::TERRAFORM)
            .provider("aws".to_string())
            .rego_query(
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
            )
            .severity(SecurityIaCCustomRuleSeverity::HIGH),
        "custom-terraform-aws-s3-bucket-without-encryption".to_string(),
        SecurityIaCCustomRuleType::IAC_CUSTOM_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_security_ia_c_custom_rule", true);
    let api = CodeSecurityAPI::with_config(configuration);
    let resp = api
        .update_security_ia_c_custom_rule("rule_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
