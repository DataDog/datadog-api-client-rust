// Update deployment gate evaluation feedback returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_deployment_gates::DeploymentGatesAPI;
use datadog_api_client::datadogV2::model::DeploymentGateFeedbackDataType;
use datadog_api_client::datadogV2::model::DeploymentGateFeedbackLegacyValue;
use datadog_api_client::datadogV2::model::DeploymentGateFeedbackVerdict;
use datadog_api_client::datadogV2::model::UpdateDeploymentGateEvaluationFeedbackAttributes;
use datadog_api_client::datadogV2::model::UpdateDeploymentGateEvaluationFeedbackData;
use datadog_api_client::datadogV2::model::UpdateDeploymentGateEvaluationFeedbackRequest;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = UpdateDeploymentGateEvaluationFeedbackRequest::new(
        UpdateDeploymentGateEvaluationFeedbackData::new(
            UpdateDeploymentGateEvaluationFeedbackAttributes::new()
                .comment(Some(
                    "Confirmed as a real regression after checking error logs.".to_string(),
                ))
                .feedback(DeploymentGateFeedbackLegacyValue::FALSE_POSITIVE)
                .verdict(DeploymentGateFeedbackVerdict::INCORRECT),
            Uuid::parse_str("4e1eac85-8c51-4e88-a05d-9fac2b1d4a04").expect("invalid UUID"),
            DeploymentGateFeedbackDataType::DEPLOYMENT_GATE_FEEDBACK,
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_deployment_gate_evaluation_feedback", true);
    let api = DeploymentGatesAPI::with_config(configuration);
    let resp = api
        .update_deployment_gate_evaluation_feedback(
            Uuid::parse_str("7853af70-e6bf-49d8-a6cc-1b9b50ef0537").expect("invalid UUID"),
            Uuid::parse_str("4e1eac85-8c51-4e88-a05d-9fac2b1d4a04").expect("invalid UUID"),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
