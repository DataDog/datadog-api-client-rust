// Detach initial folder contents returns empty linkage
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebooks_folders::NotebooksFoldersAPI;
use datadog_api_client::datadogV2::model::FolderItemResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderItemsRequest;
use datadog_api_client::datadogV2::model::FolderNotebookResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderNotebookType;
use datadog_api_client::datadogV2::model::FolderResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderType;

#[tokio::main]
async fn main() {
    // there is a valid "folder_with_initial_contents" in the system
    let folder_with_initial_contents_data_id =
        uuid::Uuid::parse_str(&std::env::var("FOLDER_WITH_INITIAL_CONTENTS_DATA_ID").unwrap())
            .expect("Invalid UUID");

    // there is a valid "destination_folder" in the system
    let destination_folder_data_id =
        uuid::Uuid::parse_str(&std::env::var("DESTINATION_FOLDER_DATA_ID").unwrap())
            .expect("Invalid UUID");

    // there is a valid "notebook" in the system
    let body = FolderItemsRequest::new(vec![
        FolderItemResourceIdentifier::FolderResourceIdentifier(Box::new(
            FolderResourceIdentifier::new(destination_folder_data_id.clone(), FolderType::FOLDERS),
        )),
        FolderItemResourceIdentifier::FolderNotebookResourceIdentifier(Box::new(
            FolderNotebookResourceIdentifier::new(
                "123456".to_string(),
                FolderNotebookType::NOTEBOOKS,
            ),
        )),
    ]);
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_folder", true);
    configuration.set_unstable_operation_enabled("v2.delete_folder", true);
    configuration.set_unstable_operation_enabled("v2.remove_folder_items", true);
    let api = NotebooksFoldersAPI::with_config(configuration);
    let resp = api
        .remove_folder_items(folder_with_initial_contents_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
