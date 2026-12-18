// Aggregate RUM session timeseries returns "Successful response" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_rum::RUMAPI;
use datadog_api_client::datadogV2::model::RUMTimeseriesAggregation;
use datadog_api_client::datadogV2::model::RUMTimeseriesName;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = RUMAPI::with_config(configuration);
    let resp = api
        .aggregate_rum_timeseries(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            Uuid::parse_str("15941ba1-e256-4701-9443-96c824b13e88").expect("invalid UUID"),
            RUMTimeseriesName::CPU,
            1785924000000,
            1785924001000,
            vec![RUMTimeseriesAggregation::MIN, RUMTimeseriesAggregation::MAX],
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
