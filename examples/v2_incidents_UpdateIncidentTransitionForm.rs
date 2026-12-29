// Update an incident transition form returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentTransitionFormPatchDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentTransitionFormPatchDataRequest;
use datadog_api_client::datadogV2::model::IncidentTransitionFormPatchRequest;
use datadog_api_client::datadogV2::model::IncidentTransitionFormType;

#[tokio::main]
async fn main() {
    // there is a valid "incident_transition_form" in the system
    let incident_transition_form_data_id =
        uuid::Uuid::parse_str(&std::env::var("INCIDENT_TRANSITION_FORM_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let body =
        IncidentTransitionFormPatchRequest::new(IncidentTransitionFormPatchDataRequest::new(
            IncidentTransitionFormPatchDataAttributesRequest::new().elements(vec![]),
            incident_transition_form_data_id.clone(),
            IncidentTransitionFormType::TRANSITION_FORMS,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_incident_transition_form", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_transition_form(incident_transition_form_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
