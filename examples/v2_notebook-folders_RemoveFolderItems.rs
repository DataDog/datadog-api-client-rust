// Remove items from a notebook folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;
use datadog_api_client::datadogV2::model::FolderItemResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderItemsRequest;
use datadog_api_client::datadogV2::model::FolderNotebookResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderNotebookType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = FolderItemsRequest::new(vec![
        FolderItemResourceIdentifier::FolderNotebookResourceIdentifier(Box::new(
            FolderNotebookResourceIdentifier::new(
                "12345".to_string(),
                FolderNotebookType::NOTEBOOKS,
            ),
        )),
    ]);
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.remove_folder_items", true);
    let api = NotebookFoldersAPI::with_config(configuration);
    let resp = api
        .remove_folder_items(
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
