// Create a notebook folder returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;
use datadog_api_client::datadogV2::model::FolderCreateAttributes;
use datadog_api_client::datadogV2::model::FolderCreateData;
use datadog_api_client::datadogV2::model::FolderCreateRelationships;
use datadog_api_client::datadogV2::model::FolderCreateRequest;
use datadog_api_client::datadogV2::model::FolderItemResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderItemsRequest;
use datadog_api_client::datadogV2::model::FolderNotebookResourceIdentifier;
use datadog_api_client::datadogV2::model::FolderNotebookType;
use datadog_api_client::datadogV2::model::FolderType;

#[tokio::main]
async fn main() {
    let body = FolderCreateRequest::new(
        FolderCreateData::new(
            FolderCreateAttributes::new("L".to_string()).description(None),
            FolderType::FOLDERS,
        )
        .relationships(
            FolderCreateRelationships::new().items(FolderItemsRequest::new(vec![
                FolderItemResourceIdentifier::FolderNotebookResourceIdentifier(Box::new(
                    FolderNotebookResourceIdentifier::new(
                        "12345".to_string(),
                        FolderNotebookType::NOTEBOOKS,
                    ),
                )),
            ])),
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_folder", true);
    let api = NotebookFoldersAPI::with_config(configuration);
    let resp = api.create_folder(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
