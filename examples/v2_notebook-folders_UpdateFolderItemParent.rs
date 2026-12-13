// Update an item's parent folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;
use datadog_api_client::datadogV2::model::FolderItemParentRequest;
use datadog_api_client::datadogV2::model::FolderNullableResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = FolderItemParentRequest::new(Some(FolderNullableResourceIdentifier::new(
        Uuid::parse_str("44444444-4444-4444-8444-444444444444").expect("invalid UUID"),
        FolderType::FOLDERS,
    )));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_folder_item_parent", true);
    let api = NotebookFoldersAPI::with_config(configuration);
    let resp = api
        .update_folder_item_parent("notebook:1234".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
