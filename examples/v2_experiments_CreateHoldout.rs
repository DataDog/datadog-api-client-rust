// Create a holdout returns "Created" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems;
use datadog_api_client::datadogV2::model::ExperimentsCreateHoldoutV2Request;
use datadog_api_client::datadogV2::model::ExperimentsCreateHoldoutV2RequestData;
use datadog_api_client::datadogV2::model::ExperimentsCreateHoldoutV2RequestDataAttributes;
use datadog_api_client::datadogV2::model::ExperimentsCreateManagedHoldoutV2RequestAttributes;
use datadog_api_client::datadogV2::model::ExperimentsHoldoutFilterType;
use datadog_api_client::datadogV2::model::ExperimentsHoldoutV2DTODataType;

#[tokio::main]
async fn main() {
    // there is a valid "experiment_metric" in the system
    let experiment_metric_data_id =
        uuid::Uuid::parse_str(&std::env::var("EXPERIMENT_METRIC_DATA_ID").unwrap())
            .expect("Invalid UUID");

    // there is a valid "experiment_subject_type" in the system
    let experiment_subject_type_data_id =
        uuid::Uuid::parse_str(&std::env::var("EXPERIMENT_SUBJECT_TYPE_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let body =
        ExperimentsCreateHoldoutV2Request::new(
            ExperimentsCreateHoldoutV2RequestData::new(
                ExperimentsCreateHoldoutV2RequestDataAttributes::ExperimentsCreateManagedHoldoutV2RequestAttributes(
                    Box::new(
                        ExperimentsCreateManagedHoldoutV2RequestAttributes::new(
                            DateTime::parse_from_rfc3339("2021-11-25T11:11:11+00:00")
                                .expect("Failed to parse datetime")
                                .with_timezone(&Utc),
                            DateTime::parse_from_rfc3339("2021-11-18T11:11:11+00:00")
                                .expect("Failed to parse datetime")
                                .with_timezone(&Utc),
                            vec![
                                ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems::new(
                                    true,
                                    experiment_metric_data_id.clone(),
                                )
                            ],
                            DateTime::parse_from_rfc3339("2021-11-18T11:11:11+00:00")
                                .expect("Failed to parse datetime")
                                .with_timezone(&Utc),
                            DateTime::parse_from_rfc3339("2021-11-12T11:11:11+00:00")
                                .expect("Failed to parse datetime")
                                .with_timezone(&Utc),
                            ExperimentsHoldoutFilterType::SELECTIVE,
                            "holdout-14bb9543f523edde".to_string(),
                            experiment_subject_type_data_id.clone(),
                            0.05,
                        ).uses_datadog_feature_flags(true),
                    ),
                ),
                ExperimentsHoldoutV2DTODataType::HOLDOUTS,
            ),
        );
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api.create_holdout(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
