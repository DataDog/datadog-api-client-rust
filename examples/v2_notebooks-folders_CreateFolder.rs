// Create a notebook folder returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebooks_folders::NotebooksFoldersAPI;
use datadog_api_client::datadogV2::model::FolderCreateAttributes;
use datadog_api_client::datadogV2::model::FolderCreateData;
use datadog_api_client::datadogV2::model::FolderCreateRequest;
use datadog_api_client::datadogV2::model::FolderType;

#[tokio::main]
async fn main() {
    let body = FolderCreateRequest::new(FolderCreateData::new(
        FolderCreateAttributes::new("nbk-876-bdd-create-Example-Notebooks-Folder".to_string())
            .description(Some("Created by the API BDD suite".to_string())),
        FolderType::FOLDERS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_folder", true);
    configuration.set_unstable_operation_enabled("v2.delete_folder", true);
    let api = NotebooksFoldersAPI::with_config(configuration);
    let resp = api.create_folder(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
