// List notebook folders returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebooks_folders::ListFoldersOptionalParams;
use datadog_api_client::datadogV2::api_notebooks_folders::NotebooksFoldersAPI;

#[tokio::main]
async fn main() {
    // there is a valid "folder" in the system
    let folder_data_attributes_name = std::env::var("FOLDER_DATA_ATTRIBUTES_NAME").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_folder", true);
    configuration.set_unstable_operation_enabled("v2.delete_folder", true);
    configuration.set_unstable_operation_enabled("v2.list_folders", true);
    let api = NotebooksFoldersAPI::with_config(configuration);
    let resp = api
        .list_folders(
            ListFoldersOptionalParams::default()
                .filter_q(folder_data_attributes_name.clone())
                .page_number(1)
                .page_size(1),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
