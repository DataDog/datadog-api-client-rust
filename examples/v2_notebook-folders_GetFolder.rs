// Get a notebook folder returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_notebook_folders::GetFolderOptionalParams;
use datadog_api_client::datadogV2::api_notebook_folders::NotebookFoldersAPI;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_folder", true);
    let api = NotebookFoldersAPI::with_config(configuration);
    let resp = api
        .get_folder(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            GetFolderOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
