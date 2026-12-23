// Update an incident timestamp override returns "OK" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentTimestampOverridePatchDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentTimestampOverridePatchDataRequest;
use datadog_api_client::datadogV2::model::IncidentTimestampOverridePatchRequest;
use datadog_api_client::datadogV2::model::IncidentTimestampOverrideType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentTimestampOverridePatchRequest::new(
        IncidentTimestampOverridePatchDataRequest::new(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            IncidentTimestampOverrideType::INCIDENTS_TIMESTAMP_OVERRIDES,
        )
        .attributes(IncidentTimestampOverridePatchDataAttributesRequest::new(
            DateTime::parse_from_rfc3339("2024-01-01T10:00:00+00:00")
                .expect("Failed to parse datetime")
                .with_timezone(&Utc),
        )),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_timestamp_override", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_timestamp_override(
            "incident_id".to_string(),
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
