// Update a custom pricing rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_agent_observability::AgentObservabilityAPI;
use datadog_api_client::datadogV2::model::LLMObsCustomPricingRuleKind;
use datadog_api_client::datadogV2::model::LLMObsCustomPricingRuleType;
use datadog_api_client::datadogV2::model::LLMObsCustomPricingRuleUpdateAttributes;
use datadog_api_client::datadogV2::model::LLMObsCustomPricingRuleUpdateData;
use datadog_api_client::datadogV2::model::LLMObsCustomPricingRuleUpdateRequest;
use datadog_api_client::datadogV2::model::LLMObsCustomPricingServiceTier;
use datadog_api_client::datadogV2::model::LLMObsCustomPricingTier;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = LLMObsCustomPricingRuleUpdateRequest::new(LLMObsCustomPricingRuleUpdateData::new(
        LLMObsCustomPricingRuleUpdateAttributes::new()
            .applies_to_tools(None)
            .cache_audio_read_mtok(None)
            .cache_image_read_mtok(None)
            .cache_read_input_mtok(None)
            .cache_write_mtok(None)
            .extra_tiers(Some(vec![LLMObsCustomPricingTier::new(200000)
                .cache_audio_read_mtok(0.5 as f64)
                .cache_image_read_mtok(0.5 as f64)
                .cache_read_input_mtok(0.5 as f64)
                .cache_write_mtok(3.75 as f64)
                .input_audio_mtok(40.0 as f64)
                .input_image_mtok(5.0 as f64)
                .non_cached_input_mtok(5.0 as f64)
                .output_audio_mtok(80.0 as f64)
                .output_image_mtok(40.0 as f64)
                .output_mtok(22.5 as f64)
                .storage_search_kcall(2.5 as f64)
                .web_search_kcall(10.0 as f64)]))
            .input_audio_mtok(None)
            .input_image_mtok(None)
            .model_id(Some("gpt-4o".to_string()))
            .model_match(None)
            .multiplier(None)
            .non_cached_input_mtok(None)
            .output_audio_mtok(None)
            .output_image_mtok(None)
            .output_mtok(Some(3.0 as f64))
            .provider_id(Some("openai".to_string()))
            .rule_type(LLMObsCustomPricingRuleKind::CUSTOM_CATALOG_RATES)
            .service_tier(LLMObsCustomPricingServiceTier::STANDARD)
            .storage_search_kcall(None)
            .web_search_kcall(None),
        LLMObsCustomPricingRuleType::CUSTOM_PRICING_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_llm_obs_custom_pricing_rule", true);
    let api = AgentObservabilityAPI::with_config(configuration);
    let resp = api
        .update_llm_obs_custom_pricing_rule(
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
