// Create deployment gate evaluation feedback returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_deployment_gates::DeploymentGatesAPI;
use datadog_api_client::datadogV2::model::CreateDeploymentGateEvaluationFeedbackAttributes;
use datadog_api_client::datadogV2::model::CreateDeploymentGateEvaluationFeedbackData;
use datadog_api_client::datadogV2::model::CreateDeploymentGateEvaluationFeedbackRequest;
use datadog_api_client::datadogV2::model::CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes;
use datadog_api_client::datadogV2::model::DeploymentGateEvaluationFeedbackRequestDataType;
use datadog_api_client::datadogV2::model::DeploymentGateFeedbackNotificationKind;
use datadog_api_client::datadogV2::model::DeploymentGateFeedbackVerdict;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body =
        CreateDeploymentGateEvaluationFeedbackRequest::new(
            CreateDeploymentGateEvaluationFeedbackData::new(
                CreateDeploymentGateEvaluationFeedbackAttributes
                ::CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes(
                    Box::new(
                        CreateDeploymentGateEvaluationFeedbackWithVerdictAttributes::new(
                            DeploymentGateFeedbackVerdict::INCORRECT,
                        )
                            .comment(
                                "Monitor fired due to a planned load test rather than a deployment regression.".to_string(),
                            )
                            .notification_kind(DeploymentGateFeedbackNotificationKind::BLOCKING)
                            .rule_evaluation_id(
                                Uuid::parse_str("2c9c8b63-6a3f-4c66-8e3b-7d8a0f9b2e02").expect("invalid UUID"),
                            ),
                    ),
                ),
                DeploymentGateEvaluationFeedbackRequestDataType::GATE_EVALUATION_FEEDBACK,
            ).id("9f3c7e12-4a8b-4d6e-91c2-3b5a7d9e0f12".to_string()),
        );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.create_deployment_gate_evaluation_feedback", true);
    let api = DeploymentGatesAPI::with_config(configuration);
    let resp = api
        .create_deployment_gate_evaluation_feedback(
            Uuid::parse_str("7853af70-e6bf-49d8-a6cc-1b9b50ef0537").expect("invalid UUID"),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
