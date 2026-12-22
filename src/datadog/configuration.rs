// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use lazy_static::lazy_static;
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use std::collections::HashMap;
use std::env;

#[derive(Debug, Clone)]
pub struct ServerVariable {
    pub description: String,
    pub default_value: String,
    pub enum_values: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ServerConfiguration {
    pub url: String,
    pub description: String,
    pub variables: HashMap<String, ServerVariable>,
}

impl ServerConfiguration {
    pub fn get_url(&self, variables: &HashMap<String, String>) -> String {
        let mut url = self.url.clone();
        for (name, variable) in &self.variables {
            let value = variables.get(name).unwrap_or(&variable.default_value);
            if !variable.enum_values.contains(value) && !variable.enum_values.is_empty() {
                panic!("Value {value} for variable {name} is not in the enum values");
            }
            url = url.replace(&format!("{{{name}}}"), &value);
        }
        url
    }
}

#[derive(Debug, Clone)]
pub struct APIKey {
    pub key: String,
    pub prefix: String,
}

#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct Configuration {
    pub(crate) user_agent: String,
    pub(crate) unstable_operations: HashMap<String, bool>,
    pub(crate) auth_keys: HashMap<String, APIKey>,
    pub server_index: usize,
    pub server_variables: HashMap<String, String>,
    pub server_operation_index: HashMap<String, usize>,
    pub server_operation_variables: HashMap<String, HashMap<String, String>>,
    pub proxy_url: Option<String>,
    pub enable_retry: bool,
    pub max_retries: u32,
    pub(crate) is_iac: bool,
}

impl Configuration {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_operation_host(&self, operation_str: &str) -> String {
        let operation = operation_str.to_string();
        let server_index = self
            .server_operation_index
            .get(&operation)
            .unwrap_or(&self.server_index);
        let server_variables = self
            .server_operation_variables
            .get(&operation)
            .unwrap_or(&self.server_variables);
        let servers = OPERATION_SERVERS.get(&operation).unwrap_or(&SERVERS);
        servers
            .get(*server_index)
            .expect(&format!("Server index for operation {operation} not found"))
            .get_url(&server_variables)
    }

    pub fn set_unstable_operation_enabled(&mut self, operation: &str, enabled: bool) -> bool {
        if self.unstable_operations.contains_key(operation) {
            self.unstable_operations
                .insert(operation.to_string(), enabled);
            return true;
        }

        warn!("Operation {operation} is not an unstable operation, can't enable/disable");
        false
    }

    pub fn is_unstable_operation_enabled(&self, operation: &str) -> bool {
        if self.unstable_operations.contains_key(operation) {
            return self.unstable_operations.get(operation).unwrap().clone();
        }

        warn!("Operation {operation} is not an unstable operation, is always enabled");
        false
    }

    pub fn is_unstable_operation(&self, operation: &str) -> bool {
        if self.unstable_operations.contains_key(operation) {
            return true;
        }

        false
    }

    pub fn set_auth_key(&mut self, operation_str: &str, api_key: APIKey) {
        self.auth_keys.insert(operation_str.to_string(), api_key);
    }

    pub fn set_proxy_url(&mut self, proxy_url: Option<String>) {
        self.proxy_url = proxy_url;
    }

    pub fn set_retry(&mut self, enable_retry: bool, max_retries: u32) {
        self.enable_retry = enable_retry;
        self.max_retries = max_retries;
    }

    pub fn set_is_iac(&mut self, is_iac: bool) {
        self.is_iac = is_iac;
    }

    pub(crate) fn apply_headers(&self, builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
        if !self.is_iac {
            return builder;
        }
        let mut default_headers = HeaderMap::new();
        default_headers.insert(MANAGED_BY_HEADER_NAME, HeaderValue::from_static("iac"));
        builder.default_headers(default_headers)
    }
}

impl Default for Configuration {
    fn default() -> Self {
        let unstable_operations = HashMap::from([
            ("v2.create_fleet_config_policy_v2".to_owned(), false),
            ("v2.create_fleet_schedule".to_owned(), false),
            ("v2.delete_fleet_config_policy_v2".to_owned(), false),
            ("v2.delete_fleet_schedule".to_owned(), false),
            ("v2.get_fleet_config_policy_v2".to_owned(), false),
            ("v2.list_fleet_agent_tracers".to_owned(), false),
            ("v2.list_fleet_config_policies_v2".to_owned(), false),
            ("v2.list_fleet_tracers".to_owned(), false),
            ("v2.trigger_fleet_schedule".to_owned(), false),
            ("v2.update_fleet_config_policy_v2".to_owned(), false),
            ("v2.update_fleet_schedule".to_owned(), false),
            ("v2.create_annotation".to_owned(), false),
            ("v2.delete_annotation".to_owned(), false),
            ("v2.get_page_annotations".to_owned(), false),
            ("v2.list_annotations".to_owned(), false),
            ("v2.update_annotation".to_owned(), false),
            ("v2.anonymize_users".to_owned(), false),
            ("v2.validate".to_owned(), false),
            ("v2.create_open_api".to_owned(), false),
            ("v2.delete_open_api".to_owned(), false),
            ("v2.get_open_api".to_owned(), false),
            ("v2.list_apis".to_owned(), false),
            ("v2.update_open_api".to_owned(), false),
            ("v2.bulk_create_ai_gateway_models".to_owned(), false),
            ("v2.create_ai_gateway_budget".to_owned(), false),
            (
                "v2.create_ai_gateway_data_capture_override".to_owned(),
                false,
            ),
            ("v2.create_ai_gateway_model".to_owned(), false),
            ("v2.create_ai_gateway_model_group".to_owned(), false),
            ("v2.create_ai_gateway_provider".to_owned(), false),
            ("v2.create_ai_gateway_rate_limit".to_owned(), false),
            ("v2.create_ai_gateway_routing_rule".to_owned(), false),
            ("v2.delete_ai_gateway_budget".to_owned(), false),
            (
                "v2.delete_ai_gateway_data_capture_override".to_owned(),
                false,
            ),
            ("v2.delete_ai_gateway_model".to_owned(), false),
            ("v2.delete_ai_gateway_model_by_canonical".to_owned(), false),
            ("v2.delete_ai_gateway_model_group".to_owned(), false),
            ("v2.delete_ai_gateway_model_pricing".to_owned(), false),
            (
                "v2.delete_ai_gateway_model_pricing_by_canonical".to_owned(),
                false,
            ),
            ("v2.delete_ai_gateway_policy".to_owned(), false),
            ("v2.delete_ai_gateway_provider".to_owned(), false),
            ("v2.delete_ai_gateway_rate_limit".to_owned(), false),
            ("v2.delete_ai_gateway_routing_rule".to_owned(), false),
            ("v2.get_ai_gateway_budget".to_owned(), false),
            ("v2.get_ai_gateway_budget_current_period".to_owned(), false),
            (
                "v2.get_ai_gateway_budget_instances_summary".to_owned(),
                false,
            ),
            (
                "v2.get_ai_gateway_data_capture_configuration".to_owned(),
                false,
            ),
            ("v2.get_ai_gateway_governance".to_owned(), false),
            ("v2.get_ai_gateway_model_group".to_owned(), false),
            ("v2.get_ai_gateway_model_pricing".to_owned(), false),
            (
                "v2.get_ai_gateway_model_pricing_by_canonical".to_owned(),
                false,
            ),
            ("v2.get_ai_gateway_policy".to_owned(), false),
            ("v2.get_ai_gateway_provider".to_owned(), false),
            ("v2.get_ai_gateway_rate_limit".to_owned(), false),
            (
                "v2.get_ai_gateway_rate_limit_instances_summary".to_owned(),
                false,
            ),
            ("v2.get_ai_gateway_rate_limit_usage".to_owned(), false),
            ("v2.get_ai_gateway_routing_rule".to_owned(), false),
            (
                "v2.list_ai_gateway_budget_instance_dimensions".to_owned(),
                false,
            ),
            ("v2.list_ai_gateway_budget_instances".to_owned(), false),
            ("v2.list_ai_gateway_budgets".to_owned(), false),
            ("v2.list_ai_gateway_model_groups".to_owned(), false),
            ("v2.list_ai_gateway_models".to_owned(), false),
            ("v2.list_ai_gateway_models_by_canonical".to_owned(), false),
            ("v2.list_ai_gateway_policies".to_owned(), false),
            ("v2.list_ai_gateway_provider_models".to_owned(), false),
            ("v2.list_ai_gateway_providers".to_owned(), false),
            ("v2.list_ai_gateway_rate_limit_instances".to_owned(), false),
            (
                "v2.list_ai_gateway_rate_limit_instances_summaries".to_owned(),
                false,
            ),
            ("v2.list_ai_gateway_rate_limits".to_owned(), false),
            ("v2.list_ai_gateway_routing_rules".to_owned(), false),
            (
                "v2.override_ai_gateway_budget_instance_capacity".to_owned(),
                false,
            ),
            (
                "v2.reset_ai_gateway_budget_instance_spend".to_owned(),
                false,
            ),
            ("v2.update_ai_gateway_budget".to_owned(), false),
            (
                "v2.update_ai_gateway_data_capture_override".to_owned(),
                false,
            ),
            ("v2.update_ai_gateway_governance".to_owned(), false),
            ("v2.update_ai_gateway_model".to_owned(), false),
            ("v2.update_ai_gateway_model_by_canonical".to_owned(), false),
            ("v2.update_ai_gateway_model_group".to_owned(), false),
            ("v2.update_ai_gateway_model_pricing".to_owned(), false),
            (
                "v2.update_ai_gateway_model_pricing_by_canonical".to_owned(),
                false,
            ),
            ("v2.update_ai_gateway_provider".to_owned(), false),
            ("v2.update_ai_gateway_rate_limit".to_owned(), false),
            ("v2.update_ai_gateway_routing_rule".to_owned(), false),
            ("v2.upsert_ai_gateway_policy".to_owned(), false),
            ("v2.create_cloud_integration_account".to_owned(), false),
            ("v2.delete_cloud_integration_account".to_owned(), false),
            ("v2.get_cloud_integration_account".to_owned(), false),
            ("v2.get_cloud_integration_account_schema".to_owned(), false),
            ("v2.list_cloud_integration_accounts".to_owned(), false),
            ("v2.update_cloud_integration_account".to_owned(), false),
            ("v2.activate_content_pack".to_owned(), false),
            ("v2.activate_integration".to_owned(), false),
            (
                "v2.batch_get_security_monitoring_dataset_dependencies".to_owned(),
                false,
            ),
            (
                "v2.bulk_create_sample_log_generation_subscriptions".to_owned(),
                false,
            ),
            (
                "v2.bulk_export_security_monitoring_terraform_resources".to_owned(),
                false,
            ),
            ("v2.cancel_historical_job".to_owned(), false),
            (
                "v2.cancel_security_monitoring_batch_migration".to_owned(),
                false,
            ),
            ("v2.convert_job_result_to_signal".to_owned(), false),
            (
                "v2.convert_security_monitoring_terraform_resource".to_owned(),
                false,
            ),
            ("v2.create_io_c_triage_state".to_owned(), false),
            (
                "v2.create_sample_log_generation_subscription".to_owned(),
                false,
            ),
            (
                "v2.create_security_findings_automation_due_date_rule".to_owned(),
                false,
            ),
            (
                "v2.create_security_findings_automation_inbox_rule".to_owned(),
                false,
            ),
            (
                "v2.create_security_findings_automation_mute_rule".to_owned(),
                false,
            ),
            (
                "v2.create_security_findings_automation_severity_modifier_rule".to_owned(),
                false,
            ),
            (
                "v2.create_security_findings_automation_ticket_creation_rule".to_owned(),
                false,
            ),
            (
                "v2.create_security_findings_notification_rule".to_owned(),
                false,
            ),
            (
                "v2.create_security_monitoring_batch_migration".to_owned(),
                false,
            ),
            (
                "v2.create_security_monitoring_batch_migration_resources".to_owned(),
                false,
            ),
            ("v2.create_security_monitoring_dataset".to_owned(), false),
            (
                "v2.create_security_monitoring_integration_config".to_owned(),
                false,
            ),
            ("v2.create_static_analysis_ast".to_owned(), false),
            (
                "v2.create_static_analysis_server_analysis".to_owned(),
                false,
            ),
            ("v2.deactivate_content_pack".to_owned(), false),
            ("v2.deactivate_integration".to_owned(), false),
            ("v2.delete_historical_job".to_owned(), false),
            (
                "v2.delete_sample_log_generation_subscription".to_owned(),
                false,
            ),
            (
                "v2.delete_security_findings_automation_due_date_rule".to_owned(),
                false,
            ),
            (
                "v2.delete_security_findings_automation_inbox_rule".to_owned(),
                false,
            ),
            (
                "v2.delete_security_findings_automation_mute_rule".to_owned(),
                false,
            ),
            (
                "v2.delete_security_findings_automation_severity_modifier_rule".to_owned(),
                false,
            ),
            (
                "v2.delete_security_findings_automation_ticket_creation_rule".to_owned(),
                false,
            ),
            (
                "v2.delete_security_findings_notification_rule".to_owned(),
                false,
            ),
            (
                "v2.delete_security_monitoring_batch_migration".to_owned(),
                false,
            ),
            (
                "v2.delete_security_monitoring_batch_migration_resources".to_owned(),
                false,
            ),
            ("v2.delete_security_monitoring_dataset".to_owned(), false),
            (
                "v2.delete_security_monitoring_integration_config".to_owned(),
                false,
            ),
            (
                "v2.disable_security_findings_automation_default_inbox_rule".to_owned(),
                false,
            ),
            (
                "v2.enable_security_findings_automation_default_inbox_rule".to_owned(),
                false,
            ),
            (
                "v2.export_security_monitoring_terraform_resource".to_owned(),
                false,
            ),
            ("v2.get_aws_identity_center_aws_accounts".to_owned(), false),
            ("v2.get_content_packs_states".to_owned(), false),
            ("v2.get_entity_context".to_owned(), false),
            ("v2.get_entity_context_recently_updated".to_owned(), false),
            ("v2.get_entra_id_azure_app_registrations".to_owned(), false),
            ("v2.get_finding".to_owned(), false),
            ("v2.get_historical_job".to_owned(), false),
            ("v2.get_indicator_of_compromise".to_owned(), false),
            ("v2.get_matching_signals".to_owned(), false),
            ("v2.get_remediation_group".to_owned(), false),
            ("v2.get_secrets_rules".to_owned(), false),
            (
                "v2.get_security_findings_automation_default_inbox_rule".to_owned(),
                false,
            ),
            (
                "v2.get_security_findings_automation_due_date_rule".to_owned(),
                false,
            ),
            (
                "v2.get_security_findings_automation_inbox_rule".to_owned(),
                false,
            ),
            (
                "v2.get_security_findings_automation_mute_rule".to_owned(),
                false,
            ),
            (
                "v2.get_security_findings_automation_severity_modifier_rule".to_owned(),
                false,
            ),
            (
                "v2.get_security_findings_automation_ticket_creation_rule".to_owned(),
                false,
            ),
            (
                "v2.get_security_findings_notification_rule".to_owned(),
                false,
            ),
            ("v2.get_security_monitoring_dataset".to_owned(), false),
            (
                "v2.get_security_monitoring_dataset_by_version".to_owned(),
                false,
            ),
            (
                "v2.get_security_monitoring_dataset_version_history".to_owned(),
                false,
            ),
            ("v2.get_security_monitoring_histsignal".to_owned(), false),
            (
                "v2.get_security_monitoring_histsignals_by_job_id".to_owned(),
                false,
            ),
            (
                "v2.get_security_monitoring_integration_config".to_owned(),
                false,
            ),
            ("v2.get_security_monitoring_rule_proposal".to_owned(), false),
            ("v2.get_signal_entities".to_owned(), false),
            ("v2.get_single_entity_context".to_owned(), false),
            ("v2.get_static_analysis_default_rulesets".to_owned(), false),
            ("v2.get_static_analysis_node_types".to_owned(), false),
            ("v2.get_static_analysis_ruleset".to_owned(), false),
            ("v2.get_static_analysis_tree_sitter_wasm".to_owned(), false),
            ("v2.import_security_vulnerabilities".to_owned(), false),
            ("v2.list_findings".to_owned(), false),
            ("v2.list_historical_jobs".to_owned(), false),
            ("v2.list_indicators_of_compromise".to_owned(), false),
            ("v2.list_multiple_rulesets".to_owned(), false),
            (
                "v2.list_sample_log_generation_subscriptions".to_owned(),
                false,
            ),
            ("v2.list_scanned_assets_metadata".to_owned(), false),
            (
                "v2.list_security_findings_automation_default_inbox_rules".to_owned(),
                false,
            ),
            (
                "v2.list_security_findings_automation_due_date_rules".to_owned(),
                false,
            ),
            (
                "v2.list_security_findings_automation_inbox_rules".to_owned(),
                false,
            ),
            (
                "v2.list_security_findings_automation_mute_rules".to_owned(),
                false,
            ),
            (
                "v2.list_security_findings_automation_severity_modifier_rules".to_owned(),
                false,
            ),
            (
                "v2.list_security_findings_automation_ticket_creation_rules".to_owned(),
                false,
            ),
            (
                "v2.list_security_findings_notification_rules".to_owned(),
                false,
            ),
            (
                "v2.list_security_monitoring_batch_migration_resources".to_owned(),
                false,
            ),
            (
                "v2.list_security_monitoring_batch_migrations".to_owned(),
                false,
            ),
            ("v2.list_security_monitoring_datasets".to_owned(), false),
            ("v2.list_security_monitoring_histsignals".to_owned(), false),
            (
                "v2.list_security_monitoring_integration_configs".to_owned(),
                false,
            ),
            ("v2.list_static_analysis_codegen_rulesets".to_owned(), false),
            ("v2.list_vulnerabilities".to_owned(), false),
            ("v2.list_vulnerable_assets".to_owned(), false),
            (
                "v2.publish_security_monitoring_batch_migration".to_owned(),
                false,
            ),
            (
                "v2.reorder_security_findings_automation_due_date_rules".to_owned(),
                false,
            ),
            (
                "v2.reorder_security_findings_automation_inbox_rules".to_owned(),
                false,
            ),
            (
                "v2.reorder_security_findings_automation_mute_rules".to_owned(),
                false,
            ),
            (
                "v2.reorder_security_findings_automation_severity_modifier_rules".to_owned(),
                false,
            ),
            (
                "v2.reorder_security_findings_automation_ticket_creation_rules".to_owned(),
                false,
            ),
            ("v2.run_historical_job".to_owned(), false),
            ("v2.search_remediation_groups".to_owned(), false),
            (
                "v2.search_security_monitoring_histsignals".to_owned(),
                false,
            ),
            (
                "v2.send_security_findings_notification_preview".to_owned(),
                false,
            ),
            (
                "v2.start_security_monitoring_batch_migration".to_owned(),
                false,
            ),
            (
                "v2.start_security_monitoring_rule_proposal".to_owned(),
                false,
            ),
            (
                "v2.update_security_findings_automation_due_date_rule".to_owned(),
                false,
            ),
            (
                "v2.update_security_findings_automation_inbox_rule".to_owned(),
                false,
            ),
            (
                "v2.update_security_findings_automation_mute_rule".to_owned(),
                false,
            ),
            (
                "v2.update_security_findings_automation_severity_modifier_rule".to_owned(),
                false,
            ),
            (
                "v2.update_security_findings_automation_ticket_creation_rule".to_owned(),
                false,
            ),
            (
                "v2.update_security_findings_notification_rule".to_owned(),
                false,
            ),
            (
                "v2.update_security_monitoring_batch_migration".to_owned(),
                false,
            ),
            (
                "v2.update_security_monitoring_batch_migration_resource".to_owned(),
                false,
            ),
            ("v2.update_security_monitoring_dataset".to_owned(), false),
            (
                "v2.update_security_monitoring_integration_config".to_owned(),
                false,
            ),
            (
                "v2.validate_security_monitoring_integration_config".to_owned(),
                false,
            ),
            (
                "v2.validate_security_monitoring_integration_credentials".to_owned(),
                false,
            ),
            ("v2.get_rule_based_view".to_owned(), false),
            ("v2.aggregate_cost_recommendations".to_owned(), false),
            ("v2.create_unit_cost".to_owned(), false),
            ("v2.delete_unit_cost".to_owned(), false),
            ("v2.get_commitments_commitment_list".to_owned(), false),
            ("v2.get_commitments_coverage_scalar".to_owned(), false),
            ("v2.get_commitments_coverage_timeseries".to_owned(), false),
            (
                "v2.get_commitments_on_demand_hotspots_scalar".to_owned(),
                false,
            ),
            ("v2.get_commitments_savings_scalar".to_owned(), false),
            ("v2.get_commitments_savings_timeseries".to_owned(), false),
            ("v2.get_commitments_utilization_scalar".to_owned(), false),
            (
                "v2.get_commitments_utilization_timeseries".to_owned(),
                false,
            ),
            ("v2.get_cost_anomaly".to_owned(), false),
            ("v2.get_cost_tag_metadata_currency".to_owned(), false),
            ("v2.get_unit_cost".to_owned(), false),
            ("v2.list_cost_anomalies".to_owned(), false),
            ("v2.list_cost_tag_key_sources".to_owned(), false),
            ("v2.list_cost_tag_metadata".to_owned(), false),
            ("v2.list_cost_tag_metadata_metrics".to_owned(), false),
            ("v2.list_cost_tag_metadata_months".to_owned(), false),
            ("v2.list_cost_tag_metadata_orchestrators".to_owned(), false),
            ("v2.list_unit_costs".to_owned(), false),
            ("v2.search_cost_recommendations".to_owned(), false),
            ("v2.update_unit_cost".to_owned(), false),
            ("v2.create_quotas".to_owned(), false),
            ("v2.create_temporary_grant_request".to_owned(), false),
            ("v2.delete_pending_quota".to_owned(), false),
            ("v2.delete_quota".to_owned(), false),
            ("v2.delete_requested_temporary_grant".to_owned(), false),
            ("v2.delete_temporary_grant_request".to_owned(), false),
            ("v2.get_my_temporary_grant_request".to_owned(), false),
            ("v2.get_quota".to_owned(), false),
            ("v2.get_temporary_grant_request".to_owned(), false),
            ("v2.list_my_temporary_grant_requests".to_owned(), false),
            ("v2.list_quotas".to_owned(), false),
            ("v2.list_temporary_grant_requests".to_owned(), false),
            ("v2.update_quota".to_owned(), false),
            ("v2.update_temporary_grant_request".to_owned(), false),
            ("v2.create_ownership_feedback".to_owned(), false),
            ("v2.get_ownership_evidence".to_owned(), false),
            ("v2.get_ownership_inference".to_owned(), false),
            ("v2.get_ownership_settings".to_owned(), false),
            ("v2.get_ownership_untagged_findings".to_owned(), false),
            ("v2.list_ownership_history".to_owned(), false),
            ("v2.list_ownership_history_by_owner_type".to_owned(), false),
            ("v2.list_ownership_inferences".to_owned(), false),
            ("v2.post_ownership_settings".to_owned(), false),
            ("v2.get_csm_agentless_host_facet_info".to_owned(), false),
            ("v2.get_csm_unified_host_facet_info".to_owned(), false),
            ("v2.list_csm_agentless_host_facets".to_owned(), false),
            ("v2.list_csm_agentless_hosts".to_owned(), false),
            ("v2.list_csm_unified_host_facets".to_owned(), false),
            ("v2.list_csm_unified_hosts".to_owned(), false),
            (
                "v2.list_shared_dashboards_by_dashboard_id".to_owned(),
                false,
            ),
            ("v2.create_dashboard_secure_embed".to_owned(), false),
            ("v2.delete_dashboard_secure_embed".to_owned(), false),
            ("v2.get_dashboard_secure_embed".to_owned(), false),
            ("v2.update_dashboard_secure_embed".to_owned(), false),
            ("v2.get_dashboard_usage".to_owned(), false),
            ("v2.list_dashboards_usage".to_owned(), false),
            (
                "v2.get_data_observability_monitor_run_status".to_owned(),
                false,
            ),
            ("v2.run_data_observability_monitor".to_owned(), false),
            ("v2.create_dataset".to_owned(), false),
            ("v2.delete_dataset".to_owned(), false),
            ("v2.get_all_datasets".to_owned(), false),
            ("v2.get_dataset".to_owned(), false),
            ("v2.update_dataset".to_owned(), false),
            ("v2.add_error_tracking_issue_team_owner".to_owned(), false),
            ("v2.get_error_tracking_ingestion_summary".to_owned(), false),
            (
                "v2.get_error_tracking_issue_impacted_accounts".to_owned(),
                false,
            ),
            (
                "v2.get_error_tracking_issue_impacted_users".to_owned(),
                false,
            ),
            ("v2.get_issue_impact".to_owned(), false),
            ("v2.list_error_tracking_skip_reasons".to_owned(), false),
            (
                "v2.remove_error_tracking_issue_team_owner".to_owned(),
                false,
            ),
            ("v2.snooze_issue".to_owned(), false),
            ("v2.get_eudm_device".to_owned(), false),
            ("v2.get_eudm_devices".to_owned(), false),
            ("v2.create_event_pipeline".to_owned(), false),
            ("v2.delete_event_pipeline".to_owned(), false),
            ("v2.get_event_pipeline".to_owned(), false),
            ("v2.get_event_pipeline_order".to_owned(), false),
            ("v2.list_event_pipelines".to_owned(), false),
            ("v2.update_event_pipeline".to_owned(), false),
            ("v2.update_event_pipeline_order".to_owned(), false),
            ("v2.create_bandit".to_owned(), false),
            ("v2.delete_bandit".to_owned(), false),
            ("v2.get_bandit".to_owned(), false),
            ("v2.get_bandit_results".to_owned(), false),
            ("v2.get_bandit_traffic_summary".to_owned(), false),
            ("v2.list_bandit_policies".to_owned(), false),
            ("v2.list_bandits".to_owned(), false),
            ("v2.patch_bandit".to_owned(), false),
            ("v2.pause_bandit".to_owned(), false),
            ("v2.refresh_bandit".to_owned(), false),
            ("v2.resume_bandit".to_owned(), false),
            ("v2.start_bandit".to_owned(), false),
            ("v2.stop_bandit".to_owned(), false),
            ("v2.add_folder_item_parent".to_owned(), false),
            ("v2.add_folder_items".to_owned(), false),
            ("v2.create_folder".to_owned(), false),
            ("v2.delete_folder".to_owned(), false),
            ("v2.get_folder".to_owned(), false),
            ("v2.list_folder_items".to_owned(), false),
            ("v2.list_folders".to_owned(), false),
            ("v2.remove_folder_item_parent".to_owned(), false),
            ("v2.remove_folder_items".to_owned(), false),
            ("v2.update_folder".to_owned(), false),
            ("v2.update_folder_item_parent".to_owned(), false),
            ("v2.clone_form".to_owned(), false),
            ("v2.create_and_publish_form".to_owned(), false),
            ("v2.create_form".to_owned(), false),
            ("v2.delete_form".to_owned(), false),
            ("v2.get_form".to_owned(), false),
            ("v2.list_forms".to_owned(), false),
            ("v2.publish_form".to_owned(), false),
            ("v2.update_form".to_owned(), false),
            ("v2.upsert_and_publish_form_version".to_owned(), false),
            ("v2.upsert_form_version".to_owned(), false),
            ("v2.update_org_saml_configurations".to_owned(), false),
            ("v2.create_telemetry_quota".to_owned(), false),
            ("v2.delete_telemetry_quota".to_owned(), false),
            ("v2.get_governance_config".to_owned(), false),
            ("v2.get_governance_control".to_owned(), false),
            (
                "v2.get_governance_control_notification_settings".to_owned(),
                false,
            ),
            ("v2.get_governance_detection".to_owned(), false),
            ("v2.get_governance_notification_settings".to_owned(), false),
            ("v2.get_telemetry_quota".to_owned(), false),
            ("v2.list_governance_control_detections".to_owned(), false),
            ("v2.list_governance_controls".to_owned(), false),
            ("v2.list_governance_insights".to_owned(), false),
            ("v2.list_telemetry_quotas".to_owned(), false),
            ("v2.mitigate_governance_detections".to_owned(), false),
            ("v2.update_governance_control".to_owned(), false),
            (
                "v2.update_governance_control_notification_settings".to_owned(),
                false,
            ),
            ("v2.update_governance_detection".to_owned(), false),
            (
                "v2.update_governance_notification_settings".to_owned(),
                false,
            ),
            ("v2.update_telemetry_quota".to_owned(), false),
            ("v2.create_tag_rule".to_owned(), false),
            ("v2.delete_tag_rule".to_owned(), false),
            ("v2.get_tag_rule".to_owned(), false),
            ("v2.get_tag_rule_score".to_owned(), false),
            ("v2.list_tag_rules".to_owned(), false),
            ("v2.update_tag_rule".to_owned(), false),
            ("v2.cancel_gpu_benchmark_run".to_owned(), false),
            ("v2.cancel_gpu_benchmark_sweep".to_owned(), false),
            ("v2.compare_gpu_benchmark_run".to_owned(), false),
            ("v2.compare_gpu_benchmark_sweep".to_owned(), false),
            ("v2.complete_gpu_benchmark_dataset".to_owned(), false),
            ("v2.create_gpu_benchmark".to_owned(), false),
            ("v2.create_gpu_benchmark_dataset".to_owned(), false),
            ("v2.create_gpu_benchmark_run".to_owned(), false),
            ("v2.create_gpu_benchmark_sweep".to_owned(), false),
            (
                "v2.declare_gpu_benchmark_run_endpoint_config".to_owned(),
                false,
            ),
            ("v2.delete_gpu_benchmark".to_owned(), false),
            ("v2.delete_gpu_benchmark_dataset".to_owned(), false),
            ("v2.get_gpu_benchmark".to_owned(), false),
            ("v2.get_gpu_benchmark_dataset".to_owned(), false),
            ("v2.get_gpu_benchmark_run".to_owned(), false),
            ("v2.get_gpu_benchmark_sweep".to_owned(), false),
            ("v2.import_gpu_benchmark_run".to_owned(), false),
            ("v2.list_gpu_benchmark_datasets".to_owned(), false),
            ("v2.list_gpu_benchmark_runs".to_owned(), false),
            ("v2.list_gpu_benchmarks".to_owned(), false),
            ("v2.list_gpu_benchmark_sweeps".to_owned(), false),
            ("v2.test_gpu_benchmark_connection".to_owned(), false),
            ("v2.update_gpu_benchmark".to_owned(), false),
            ("v2.upload_gpu_benchmark_dataset_part".to_owned(), false),
            ("v2.create_hamr_org_connection".to_owned(), false),
            ("v2.get_hamr_org_connection".to_owned(), false),
            ("v2.delete_entity_integration_config".to_owned(), false),
            ("v2.get_entity_integration_config".to_owned(), false),
            ("v2.update_entity_integration_config".to_owned(), false),
            ("v2.create_global_incident_handle".to_owned(), false),
            ("v2.create_incident".to_owned(), false),
            ("v2.create_incident_attachment".to_owned(), false),
            ("v2.create_incident_configuration".to_owned(), false),
            (
                "v2.create_incident_google_chat_configuration".to_owned(),
                false,
            ),
            (
                "v2.create_incident_google_meet_configuration".to_owned(),
                false,
            ),
            ("v2.create_incident_impact_field".to_owned(), false),
            ("v2.create_incident_integration".to_owned(), false),
            ("v2.create_incident_notification_rule".to_owned(), false),
            ("v2.create_incident_notification_template".to_owned(), false),
            ("v2.create_incident_postmortem_attachment".to_owned(), false),
            ("v2.create_incident_postmortem_template".to_owned(), false),
            ("v2.create_incident_responder".to_owned(), false),
            ("v2.create_incident_rule".to_owned(), false),
            ("v2.create_incident_service_now_record".to_owned(), false),
            ("v2.create_incident_todo".to_owned(), false),
            ("v2.create_incident_type".to_owned(), false),
            ("v2.create_incident_user_defined_field".to_owned(), false),
            ("v2.create_incident_user_defined_role".to_owned(), false),
            ("v2.create_on_call_page_from_incident".to_owned(), false),
            ("v2.create_page_from_incident".to_owned(), false),
            ("v2.create_timestamp_override".to_owned(), false),
            ("v2.delete_global_incident_handle".to_owned(), false),
            ("v2.delete_incident".to_owned(), false),
            ("v2.delete_incident_attachment".to_owned(), false),
            ("v2.delete_incident_impact_field".to_owned(), false),
            ("v2.delete_incident_integration".to_owned(), false),
            ("v2.delete_incident_notification_rule".to_owned(), false),
            ("v2.delete_incident_notification_template".to_owned(), false),
            ("v2.delete_incident_postmortem_template".to_owned(), false),
            ("v2.delete_incident_responder".to_owned(), false),
            ("v2.delete_incident_rule".to_owned(), false),
            ("v2.delete_incident_todo".to_owned(), false),
            ("v2.delete_incident_type".to_owned(), false),
            ("v2.delete_incident_user_defined_field".to_owned(), false),
            ("v2.delete_incident_user_defined_role".to_owned(), false),
            ("v2.delete_timestamp_override".to_owned(), false),
            ("v2.get_global_incident_settings".to_owned(), false),
            ("v2.get_incident".to_owned(), false),
            ("v2.get_incident_ai_postmortem".to_owned(), false),
            ("v2.get_incident_integration".to_owned(), false),
            ("v2.get_incident_notification_rule".to_owned(), false),
            ("v2.get_incident_notification_template".to_owned(), false),
            ("v2.get_incident_postmortem_template".to_owned(), false),
            ("v2.get_incident_responder".to_owned(), false),
            ("v2.get_incident_rule".to_owned(), false),
            ("v2.get_incident_todo".to_owned(), false),
            ("v2.get_incident_type".to_owned(), false),
            ("v2.get_incident_user_defined_field".to_owned(), false),
            ("v2.get_incident_user_defined_role".to_owned(), false),
            ("v2.get_org_settings_by_incident_type".to_owned(), false),
            ("v2.import_incident".to_owned(), false),
            ("v2.link_page_to_incident".to_owned(), false),
            ("v2.list_global_incident_handles".to_owned(), false),
            ("v2.list_incident_attachments".to_owned(), false),
            ("v2.list_incident_impact_fields".to_owned(), false),
            ("v2.list_incident_integrations".to_owned(), false),
            ("v2.list_incident_notification_rules".to_owned(), false),
            ("v2.list_incident_notification_templates".to_owned(), false),
            ("v2.list_incident_postmortem_templates".to_owned(), false),
            ("v2.list_incident_responders".to_owned(), false),
            ("v2.list_incident_rules".to_owned(), false),
            ("v2.list_incidents".to_owned(), false),
            ("v2.list_incident_todos".to_owned(), false),
            ("v2.list_incident_types".to_owned(), false),
            ("v2.list_incident_user_defined_fields".to_owned(), false),
            ("v2.list_incident_user_defined_roles".to_owned(), false),
            ("v2.list_org_settings".to_owned(), false),
            ("v2.list_timestamp_overrides".to_owned(), false),
            ("v2.patch_incident_impact".to_owned(), false),
            ("v2.search_incidents".to_owned(), false),
            ("v2.update_global_incident_handle".to_owned(), false),
            ("v2.update_global_incident_settings".to_owned(), false),
            ("v2.update_incident".to_owned(), false),
            ("v2.update_incident_attachment".to_owned(), false),
            ("v2.update_incident_configuration".to_owned(), false),
            (
                "v2.update_incident_google_chat_configuration".to_owned(),
                false,
            ),
            (
                "v2.update_incident_google_meet_configuration".to_owned(),
                false,
            ),
            ("v2.update_incident_impact_field".to_owned(), false),
            ("v2.update_incident_integration".to_owned(), false),
            ("v2.update_incident_notification_rule".to_owned(), false),
            ("v2.update_incident_notification_template".to_owned(), false),
            ("v2.update_incident_postmortem_template".to_owned(), false),
            ("v2.update_incident_rule".to_owned(), false),
            ("v2.update_incident_todo".to_owned(), false),
            ("v2.update_incident_type".to_owned(), false),
            ("v2.update_incident_user_defined_field".to_owned(), false),
            ("v2.update_incident_user_defined_role".to_owned(), false),
            ("v2.update_timestamp_override".to_owned(), false),
            (
                "v2.create_anthropic_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_anthropic_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_anthropic_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_anthropic_usage_and_costs_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_anthropic_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_azure_open_ai_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_azure_open_ai_integration_account".to_owned(),
                false,
            ),
            ("v2.get_azure_open_ai_integration_account".to_owned(), false),
            (
                "v2.list_azure_open_ai_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_azure_open_ai_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_chat_gpt_enterprise_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_chat_gpt_enterprise_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_chat_gpt_enterprise_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_chat_gpt_enterprise_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_chat_gpt_enterprise_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_claude_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_claude_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_claude_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_claude_compliance_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_claude_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_core_weave_cloud_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_core_weave_cloud_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_core_weave_cloud_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_core_weave_cloud_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_core_weave_cloud_integration_account".to_owned(),
                false,
            ),
            ("v2.create_databricks_integration_account".to_owned(), false),
            ("v2.delete_databricks_integration_account".to_owned(), false),
            ("v2.get_databricks_integration_account".to_owned(), false),
            ("v2.list_databricks_integration_accounts".to_owned(), false),
            ("v2.update_databricks_integration_account".to_owned(), false),
            (
                "v2.create_elastic_cloud_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_elastic_cloud_integration_account".to_owned(),
                false,
            ),
            ("v2.get_elastic_cloud_integration_account".to_owned(), false),
            (
                "v2.list_elastic_cloud_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_elastic_cloud_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_git_hub_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_git_hub_costs_integration_account".to_owned(),
                false,
            ),
            ("v2.get_git_hub_costs_integration_account".to_owned(), false),
            (
                "v2.list_git_hub_costs_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_git_hub_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_nebius_cloud_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_nebius_cloud_integration_account".to_owned(),
                false,
            ),
            ("v2.get_nebius_cloud_integration_account".to_owned(), false),
            (
                "v2.list_nebius_cloud_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_nebius_cloud_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_open_ai_audit_logs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_open_ai_audit_logs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_open_ai_audit_logs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_open_ai_audit_logs_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_open_ai_audit_logs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_open_ai_codex_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_open_ai_codex_integration_account".to_owned(),
                false,
            ),
            ("v2.get_open_ai_codex_integration_account".to_owned(), false),
            (
                "v2.list_open_ai_codex_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_open_ai_codex_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_open_ai_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_open_ai_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_open_ai_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_open_ai_compliance_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_open_ai_compliance_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_open_ai_model_inference_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_open_ai_model_inference_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_open_ai_model_inference_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_open_ai_model_inference_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_open_ai_model_inference_integration_account".to_owned(),
                false,
            ),
            (
                "v2.create_open_ai_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_open_ai_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_open_ai_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_open_ai_usage_and_costs_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_open_ai_usage_and_costs_integration_account".to_owned(),
                false,
            ),
            ("v2.create_snowflake_integration_account".to_owned(), false),
            ("v2.delete_snowflake_integration_account".to_owned(), false),
            ("v2.get_snowflake_integration_account".to_owned(), false),
            ("v2.list_snowflake_integration_accounts".to_owned(), false),
            ("v2.update_snowflake_integration_account".to_owned(), false),
            (
                "v2.create_temporal_cloud_open_metrics_integration_account".to_owned(),
                false,
            ),
            (
                "v2.delete_temporal_cloud_open_metrics_integration_account".to_owned(),
                false,
            ),
            (
                "v2.get_temporal_cloud_open_metrics_integration_account".to_owned(),
                false,
            ),
            (
                "v2.list_temporal_cloud_open_metrics_integration_accounts".to_owned(),
                false,
            ),
            (
                "v2.update_temporal_cloud_open_metrics_integration_account".to_owned(),
                false,
            ),
            ("v2.create_twilio_integration_account".to_owned(), false),
            ("v2.delete_twilio_integration_account".to_owned(), false),
            ("v2.get_twilio_integration_account".to_owned(), false),
            ("v2.list_twilio_integration_accounts".to_owned(), false),
            ("v2.update_twilio_integration_account".to_owned(), false),
            ("v2.create_aws_account_ccm_config".to_owned(), false),
            ("v2.delete_aws_account_ccm_config".to_owned(), false),
            ("v2.get_aws_account_ccm_config".to_owned(), false),
            ("v2.get_aws_metric_name_filter_preview".to_owned(), false),
            ("v2.preview_aws_metric_name_filter".to_owned(), false),
            ("v2.update_aws_account_ccm_config".to_owned(), false),
            ("v2.validate_awsccm_config".to_owned(), false),
            ("v2.validate_aws_managed_policy".to_owned(), false),
            ("v2.create_jira_issue_template".to_owned(), false),
            ("v2.delete_jira_account".to_owned(), false),
            ("v2.delete_jira_issue_template".to_owned(), false),
            ("v2.get_jira_issue_template".to_owned(), false),
            ("v2.list_jira_accounts".to_owned(), false),
            ("v2.list_jira_issue_templates".to_owned(), false),
            ("v2.update_jira_issue_template".to_owned(), false),
            (
                "v2.get_cluster_autoscaling_periodic_recommendations".to_owned(),
                false,
            ),
            ("v2.cancel_archive_search".to_owned(), false),
            ("v2.create_archive_search".to_owned(), false),
            ("v2.get_archive_search".to_owned(), false),
            ("v2.list_archive_searches".to_owned(), false),
            ("v2.rehydrate_archive_search".to_owned(), false),
            ("v2.add_role_to_restriction_query".to_owned(), false),
            ("v2.create_restriction_query".to_owned(), false),
            ("v2.delete_restriction_query".to_owned(), false),
            ("v2.get_restriction_query".to_owned(), false),
            ("v2.get_role_restriction_query".to_owned(), false),
            ("v2.list_restriction_queries".to_owned(), false),
            ("v2.list_restriction_query_roles".to_owned(), false),
            ("v2.list_user_restriction_queries".to_owned(), false),
            ("v2.remove_role_from_restriction_query".to_owned(), false),
            ("v2.replace_restriction_query".to_owned(), false),
            ("v2.update_restriction_query".to_owned(), false),
            ("v2.create_tag_aggregation_rule".to_owned(), false),
            ("v2.create_tag_indexing_rule_exemption".to_owned(), false),
            ("v2.delete_tag_aggregation_rule".to_owned(), false),
            ("v2.delete_tag_indexing_rule_exemption".to_owned(), false),
            ("v2.get_tag_aggregation_rule".to_owned(), false),
            ("v2.get_tag_indexing_rule_exemption".to_owned(), false),
            ("v2.list_metric_metadata".to_owned(), false),
            ("v2.list_metric_tag_aggregation_estimates".to_owned(), false),
            ("v2.list_tag_aggregation_rules".to_owned(), false),
            ("v2.list_tag_indexing_rule_exemptions".to_owned(), false),
            ("v2.update_tag_aggregation_rule".to_owned(), false),
            ("v2.update_tag_indexing_rule_exemption".to_owned(), false),
            ("v2.add_model_lab_project_owner".to_owned(), false),
            ("v2.delete_model_lab_run".to_owned(), false),
            ("v2.get_model_lab_artifact_content".to_owned(), false),
            ("v2.get_model_lab_project".to_owned(), false),
            ("v2.get_model_lab_run".to_owned(), false),
            ("v2.list_model_lab_project_artifacts".to_owned(), false),
            ("v2.list_model_lab_project_facet_keys".to_owned(), false),
            ("v2.list_model_lab_project_facet_values".to_owned(), false),
            ("v2.list_model_lab_projects".to_owned(), false),
            ("v2.list_model_lab_run_artifacts".to_owned(), false),
            ("v2.list_model_lab_run_facet_keys".to_owned(), false),
            ("v2.list_model_lab_run_facet_values".to_owned(), false),
            ("v2.list_model_lab_runs".to_owned(), false),
            ("v2.pin_model_lab_run".to_owned(), false),
            ("v2.remove_model_lab_project_owner".to_owned(), false),
            ("v2.star_model_lab_project".to_owned(), false),
            ("v2.unpin_model_lab_run".to_owned(), false),
            ("v2.unstar_model_lab_project".to_owned(), false),
            ("v2.update_model_lab_run".to_owned(), false),
            ("v2.create_monitor_user_template".to_owned(), false),
            ("v2.delete_monitor_user_template".to_owned(), false),
            ("v2.get_monitor_user_template".to_owned(), false),
            ("v2.list_monitor_user_templates".to_owned(), false),
            ("v2.update_monitor_user_template".to_owned(), false),
            (
                "v2.validate_existing_monitor_user_template".to_owned(),
                false,
            ),
            ("v2.validate_monitor_user_template".to_owned(), false),
            ("v2.delete_scopes_restriction".to_owned(), false),
            ("v2.get_o_auth2_well_known_sites".to_owned(), false),
            ("v2.get_oidc_discovery_document".to_owned(), false),
            ("v2.get_scopes_restriction".to_owned(), false),
            ("v2.register_o_auth_client".to_owned(), false),
            ("v2.upsert_scopes_restriction".to_owned(), false),
            ("v2.disable_customer_org".to_owned(), false),
            ("v2.bulk_update_org_group_memberships".to_owned(), false),
            ("v2.create_org_group".to_owned(), false),
            ("v2.create_org_group_memberships".to_owned(), false),
            ("v2.create_org_group_policy".to_owned(), false),
            ("v2.create_org_group_policy_override".to_owned(), false),
            ("v2.delete_org_group".to_owned(), false),
            ("v2.delete_org_group_membership".to_owned(), false),
            ("v2.delete_org_group_memberships".to_owned(), false),
            ("v2.delete_org_group_policy".to_owned(), false),
            ("v2.delete_org_group_policy_override".to_owned(), false),
            ("v2.get_org_group".to_owned(), false),
            ("v2.get_org_group_membership".to_owned(), false),
            ("v2.get_org_group_policy".to_owned(), false),
            ("v2.get_org_group_policy_override".to_owned(), false),
            ("v2.list_org_group_memberships".to_owned(), false),
            ("v2.list_org_group_policies".to_owned(), false),
            ("v2.list_org_group_policy_configs".to_owned(), false),
            ("v2.list_org_group_policy_overrides".to_owned(), false),
            ("v2.list_org_group_policy_suggestions".to_owned(), false),
            ("v2.list_org_groups".to_owned(), false),
            ("v2.update_org_group".to_owned(), false),
            ("v2.update_org_group_membership".to_owned(), false),
            ("v2.update_org_group_policy".to_owned(), false),
            ("v2.update_org_group_policy_override".to_owned(), false),
            ("v2.list_role_templates".to_owned(), false),
            (
                "v2.query_product_analytics_journey_funnel".to_owned(),
                false,
            ),
            ("v2.query_product_analytics_journey_list".to_owned(), false),
            (
                "v2.query_product_analytics_journey_scalar".to_owned(),
                false,
            ),
            (
                "v2.query_product_analytics_journey_timeseries".to_owned(),
                false,
            ),
            ("v2.query_product_analytics_list".to_owned(), false),
            (
                "v2.query_product_analytics_retention_grid".to_owned(),
                false,
            ),
            (
                "v2.query_product_analytics_retention_list".to_owned(),
                false,
            ),
            (
                "v2.query_product_analytics_retention_scalar".to_owned(),
                false,
            ),
            (
                "v2.query_product_analytics_retention_timeseries".to_owned(),
                false,
            ),
            ("v2.query_product_analytics_sankey".to_owned(), false),
            ("v2.create_connection".to_owned(), false),
            ("v2.delete_connection".to_owned(), false),
            ("v2.delete_user_profile".to_owned(), false),
            ("v2.get_account_facet_info".to_owned(), false),
            ("v2.get_mapping".to_owned(), false),
            ("v2.get_user_facet_info".to_owned(), false),
            ("v2.list_connections".to_owned(), false),
            ("v2.query_accounts".to_owned(), false),
            ("v2.query_event_filtered_users".to_owned(), false),
            ("v2.query_users".to_owned(), false),
            ("v2.update_connection".to_owned(), false),
            ("v2.list_product_catalog_sk_us".to_owned(), false),
            ("v2.get_pruned_trace_by_id".to_owned(), false),
            ("v2.get_trace_by_id".to_owned(), false),
            (
                "v2.create_application_security_data_scanner".to_owned(),
                false,
            ),
            (
                "v2.delete_application_security_data_scanner".to_owned(),
                false,
            ),
            ("v2.get_application_security_data_scanner".to_owned(), false),
            ("v2.get_asm_service_by_name".to_owned(), false),
            (
                "v2.list_application_security_data_scanners".to_owned(),
                false,
            ),
            (
                "v2.update_application_security_data_scanner".to_owned(),
                false,
            ),
            ("v2.get_rum_sdk_config".to_owned(), false),
            ("v2.update_rum_sdk_config".to_owned(), false),
            ("v2.create_report_schedule".to_owned(), false),
            ("v2.patch_report_schedule".to_owned(), false),
            ("v2.create_rum_config".to_owned(), false),
            ("v2.get_rum_config".to_owned(), false),
            ("v2.update_rum_config".to_owned(), false),
            ("v2.create_scorecard_outcomes_batch".to_owned(), false),
            ("v2.get_entity_risk_contributors".to_owned(), false),
            ("v2.get_entity_risk_score".to_owned(), false),
            ("v2.list_entity_risk_scores".to_owned(), false),
            ("v2.create_security_ia_c_custom_rule".to_owned(), false),
            ("v2.delete_security_ia_c_custom_rule".to_owned(), false),
            ("v2.get_security_ia_c_custom_rule".to_owned(), false),
            (
                "v2.list_security_ia_c_custom_rule_revisions".to_owned(),
                false,
            ),
            ("v2.list_security_ia_c_custom_rules".to_owned(), false),
            ("v2.publish_security_ia_c_custom_rule".to_owned(), false),
            ("v2.update_security_ia_c_custom_rule".to_owned(), false),
            ("v2.validate_security_ia_c_custom_rule".to_owned(), false),
            ("v2.add_stix_threat_intel".to_owned(), false),
            (
                "v2.add_security_agent_outreach_policy_domain".to_owned(),
                false,
            ),
            (
                "v2.create_security_agent_situational_knowledge".to_owned(),
                false,
            ),
            ("v2.create_security_agent_skill".to_owned(), false),
            (
                "v2.delete_security_agent_situational_knowledge".to_owned(),
                false,
            ),
            ("v2.delete_security_agent_skill".to_owned(), false),
            ("v2.get_security_agent_global_knowledge".to_owned(), false),
            ("v2.get_security_agent_outreach_policy".to_owned(), false),
            (
                "v2.get_security_agent_situational_knowledge".to_owned(),
                false,
            ),
            ("v2.get_security_agent_skill".to_owned(), false),
            (
                "v2.list_security_agent_situational_knowledge".to_owned(),
                false,
            ),
            ("v2.list_security_agent_skills".to_owned(), false),
            (
                "v2.remove_security_agent_outreach_policy_domain".to_owned(),
                false,
            ),
            (
                "v2.update_security_agent_global_knowledge".to_owned(),
                false,
            ),
            ("v2.update_security_agent_outreach_mode".to_owned(), false),
            (
                "v2.update_security_agent_outreach_policy_rules".to_owned(),
                false,
            ),
            (
                "v2.update_security_agent_situational_knowledge".to_owned(),
                false,
            ),
            ("v2.update_security_agent_skill".to_owned(), false),
            ("v2.create_slo_report_job".to_owned(), false),
            ("v2.get_slo_report".to_owned(), false),
            ("v2.get_slo_report_job_status".to_owned(), false),
            ("v2.get_slo_status".to_owned(), false),
            ("v2.create_snapshot".to_owned(), false),
            ("v2.create_ai_custom_rule".to_owned(), false),
            ("v2.create_ai_custom_rule_revision".to_owned(), false),
            ("v2.create_ai_custom_ruleset".to_owned(), false),
            ("v2.create_ai_memory_violation_result".to_owned(), false),
            ("v2.create_custom_rule".to_owned(), false),
            ("v2.create_custom_rule_revision".to_owned(), false),
            ("v2.create_custom_ruleset".to_owned(), false),
            ("v2.create_sca_resolve_vulnerable_symbols".to_owned(), false),
            ("v2.create_sca_result".to_owned(), false),
            ("v2.create_sca_scan".to_owned(), false),
            ("v2.delete_ai_custom_rule".to_owned(), false),
            ("v2.delete_ai_custom_ruleset".to_owned(), false),
            ("v2.delete_ai_memory_violation_result".to_owned(), false),
            ("v2.delete_custom_rule".to_owned(), false),
            ("v2.delete_custom_ruleset".to_owned(), false),
            ("v2.get_ai_custom_rule".to_owned(), false),
            ("v2.get_ai_custom_rule_revision".to_owned(), false),
            ("v2.get_ai_custom_ruleset".to_owned(), false),
            ("v2.get_custom_rule".to_owned(), false),
            ("v2.get_custom_rule_revision".to_owned(), false),
            ("v2.get_custom_ruleset".to_owned(), false),
            ("v2.get_sca_scan".to_owned(), false),
            ("v2.list_ai_custom_rule_revisions".to_owned(), false),
            ("v2.list_ai_custom_rulesets".to_owned(), false),
            ("v2.list_ai_memory_violation_results".to_owned(), false),
            ("v2.list_ai_prompts".to_owned(), false),
            ("v2.list_custom_rule_revisions".to_owned(), false),
            ("v2.list_custom_rulesets".to_owned(), false),
            ("v2.list_sca_licenses".to_owned(), false),
            ("v2.revert_custom_rule_revision".to_owned(), false),
            ("v2.update_ai_custom_ruleset".to_owned(), false),
            ("v2.update_custom_ruleset".to_owned(), false),
            ("v2.add_member_team".to_owned(), false),
            ("v2.list_member_teams".to_owned(), false),
            ("v2.remove_member_team".to_owned(), false),
            (
                "v2.create_timeseries_anomaly_investigation".to_owned(),
                false,
            ),
            ("v2.create_web_integration_account".to_owned(), false),
            ("v2.delete_web_integration_account".to_owned(), false),
            ("v2.get_web_integration_account".to_owned(), false),
            ("v2.list_web_integration_accounts".to_owned(), false),
            ("v2.update_web_integration_account".to_owned(), false),
            ("v2.create_aws_cloud_auth_intake_mapping".to_owned(), false),
            ("v2.create_aws_cloud_auth_persona_mapping".to_owned(), false),
            (
                "v2.create_git_hub_cloud_auth_intake_mapping".to_owned(),
                false,
            ),
            (
                "v2.create_git_hub_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.create_oidc_cloud_auth_intake_mapping".to_owned(), false),
            (
                "v2.create_oidc_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.create_oidc_cloud_auth_provider".to_owned(), false),
            (
                "v2.create_terraform_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.delete_aws_cloud_auth_intake_mapping".to_owned(), false),
            ("v2.delete_aws_cloud_auth_persona_mapping".to_owned(), false),
            (
                "v2.delete_git_hub_cloud_auth_intake_mapping".to_owned(),
                false,
            ),
            (
                "v2.delete_git_hub_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.delete_oidc_cloud_auth_intake_mapping".to_owned(), false),
            (
                "v2.delete_oidc_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.delete_oidc_cloud_auth_provider".to_owned(), false),
            (
                "v2.delete_terraform_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.get_aws_cloud_auth_intake_mapping".to_owned(), false),
            ("v2.get_aws_cloud_auth_persona_mapping".to_owned(), false),
            ("v2.get_git_hub_cloud_auth_intake_mapping".to_owned(), false),
            (
                "v2.get_git_hub_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.get_oidc_cloud_auth_intake_mapping".to_owned(), false),
            ("v2.get_oidc_cloud_auth_persona_mapping".to_owned(), false),
            ("v2.get_oidc_cloud_auth_provider".to_owned(), false),
            (
                "v2.get_terraform_cloud_auth_persona_mapping".to_owned(),
                false,
            ),
            ("v2.list_aws_cloud_auth_intake_mappings".to_owned(), false),
            ("v2.list_aws_cloud_auth_persona_mappings".to_owned(), false),
            (
                "v2.list_git_hub_cloud_auth_intake_mappings".to_owned(),
                false,
            ),
            (
                "v2.list_git_hub_cloud_auth_persona_mappings".to_owned(),
                false,
            ),
            ("v2.list_oidc_cloud_auth_intake_mappings".to_owned(), false),
            ("v2.list_oidc_cloud_auth_persona_mappings".to_owned(), false),
            ("v2.list_oidc_cloud_auth_providers".to_owned(), false),
            (
                "v2.list_terraform_cloud_auth_persona_mappings".to_owned(),
                false,
            ),
            ("v2.update_aws_cloud_auth_intake_mapping".to_owned(), false),
        ]);
        let mut auth_keys: HashMap<String, APIKey> = HashMap::new();
        auth_keys.insert(
            "apiKeyAuth".to_owned(),
            APIKey {
                key: env::var("DD_API_KEY").unwrap_or_default(),
                prefix: "".to_owned(),
            },
        );
        auth_keys.insert(
            "appKeyAuth".to_owned(),
            APIKey {
                key: env::var("DD_APP_KEY").unwrap_or_default(),
                prefix: "".to_owned(),
            },
        );

        Self {
            user_agent: DEFAULT_USER_AGENT.clone(),
            unstable_operations,
            auth_keys,
            server_index: 0,
            server_variables: HashMap::from([(
                "site".into(),
                env::var("DD_SITE").unwrap_or("datadoghq.com".into()),
            )]),
            server_operation_index: HashMap::new(),
            server_operation_variables: HashMap::new(),
            proxy_url: None,
            enable_retry: false,
            max_retries: 3,
            is_iac: false,
        }
    }
}

pub(crate) const MANAGED_BY_HEADER_NAME: &str = "X-Datadog-Managed-By";

fn agent_user_agent_comment() -> String {
    let rules: &[(&str, &[&str], &[&str])] = &[
        ("claude-code", &["CLAUDECODE", "CLAUDE_CODE"], &[]),
        ("cursor", &["CURSOR_AGENT"], &["CURSOR_TRACE_ID"]),
        (
            "codex",
            &["CODEX", "OPENAI_CODEX"],
            &[
                "CODEX_SESSION_ID",
                "CODEX_THREAD_ID",
                "CODEX_VERSION",
                "CODEX_SANDBOX",
                "CODEX_CI",
            ],
        ),
        ("opencode", &["OPENCODE"], &[]),
        ("aider", &["AIDER"], &[]),
        ("cline", &["CLINE"], &[]),
        ("windsurf", &["WINDSURF_AGENT"], &[]),
        (
            "github-copilot",
            &["GITHUB_COPILOT", "COPILOT_CLI"],
            &["COPILOT_AGENT_SESSION_ID"],
        ),
        ("amazon-q", &["AMAZON_Q", "AWS_Q_DEVELOPER"], &[]),
        ("gemini-code", &["GEMINI_CODE_ASSIST"], &[]),
        ("gemini-cli", &["GEMINI_CLI"], &[]),
        ("sourcegraph-cody", &["SRC_CODY"], &[]),
        ("pi-dev", &["PI_CODING_AGENT"], &[]),
        ("devin", &[], &["DEVIN_SESSION_ID"]),
        ("hermes", &["HERMES_AGENT"], &[]),
        ("generic-agent", &["AGENT"], &[]),
    ];
    for (name, truthy, present) in rules {
        if truthy.iter().any(|key| {
            env::var(key).is_ok_and(|value| value == "1" || value.eq_ignore_ascii_case("true"))
        }) || present
            .iter()
            .any(|key| env::var(key).is_ok_and(|value| !value.is_empty()))
        {
            return format!("; ai-agent {name}");
        }
    }
    String::new()
}

lazy_static! {
    pub static ref DEFAULT_USER_AGENT: String = format!(
        "datadog-api-client-rust/{} (rust {}; os {}; arch {}{})",
        option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
        option_env!("DD_RUSTC_VERSION").unwrap_or("?"),
        env::consts::OS,
        env::consts::ARCH,
        agent_user_agent_comment(),
    );
    static ref SERVERS: Vec<ServerConfiguration> = {
        vec![
            ServerConfiguration {
                url: "https://{subdomain}.{site}".into(),
                description: "No description provided".into(),
                variables: HashMap::from([
                    (
                        "site".into(),
                        ServerVariable {
                            description: "The regional site for Datadog customers.".into(),
                            default_value: "datadoghq.com".into(),
                            enum_values: vec![
                                "datadoghq.com".into(),
                                "us3.datadoghq.com".into(),
                                "us5.datadoghq.com".into(),
                                "ap1.datadoghq.com".into(),
                                "ap2.datadoghq.com".into(),
                                "uk1.datadoghq.com".into(),
                                "datadoghq.eu".into(),
                                "ddog-gov.com".into(),
                                "us2.ddog-gov.com".into(),
                                "uk1.datadoghq.com".into(),
                            ],
                        },
                    ),
                    (
                        "subdomain".into(),
                        ServerVariable {
                            description: "The subdomain where the API is deployed.".into(),
                            default_value: "api".into(),
                            enum_values: vec![],
                        },
                    ),
                ]),
            },
            ServerConfiguration {
                url: "{protocol}://{name}".into(),
                description: "No description provided".into(),
                variables: HashMap::from([
                    (
                        "name".into(),
                        ServerVariable {
                            description: "Full site DNS name.".into(),
                            default_value: "api.datadoghq.com".into(),
                            enum_values: vec![],
                        },
                    ),
                    (
                        "protocol".into(),
                        ServerVariable {
                            description: "The protocol for accessing the API.".into(),
                            default_value: "https".into(),
                            enum_values: vec![],
                        },
                    ),
                ]),
            },
            ServerConfiguration {
                url: "https://{subdomain}.{site}".into(),
                description: "No description provided".into(),
                variables: HashMap::from([
                    (
                        "site".into(),
                        ServerVariable {
                            description: "Any Datadog deployment.".into(),
                            default_value: "datadoghq.com".into(),
                            enum_values: vec![],
                        },
                    ),
                    (
                        "subdomain".into(),
                        ServerVariable {
                            description: "The subdomain where the API is deployed.".into(),
                            default_value: "api".into(),
                            enum_values: vec![],
                        },
                    ),
                ]),
            },
        ]
    };
    static ref OPERATION_SERVERS: HashMap<String, Vec<ServerConfiguration>> = {
        HashMap::from([
            (
                "v1.get_ip_ranges".into(),
                vec![
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The regional site for Datadog customers.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "us3.datadoghq.com".into(),
                    "us5.datadoghq.com".into(),
                    "ap1.datadoghq.com".into(),
                    "ap2.datadoghq.com".into(),
                    "uk1.datadoghq.com".into(),
                    "datadoghq.eu".into(),
                    "ddog-gov.com".into(),
                    "us2.ddog-gov.com".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "ip-ranges".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "Full site DNS name.".into(),
                default_value: "ip-ranges.datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.datadoghq.com".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "ip-ranges".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v1.submit_log".into(),
                vec![
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The regional site for Datadog customers.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "us3.datadoghq.com".into(),
                    "us5.datadoghq.com".into(),
                    "ap1.datadoghq.com".into(),
                    "ap2.datadoghq.com".into(),
                    "uk1.datadoghq.com".into(),
                    "datadoghq.eu".into(),
                    "ddog-gov.com".into(),
                    "us2.ddog-gov.com".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "http-intake.logs".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "Full site DNS name.".into(),
                default_value: "http-intake.logs.datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "Any Datadog deployment.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "http-intake.logs".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.submit_ci_log".into(),
                vec![
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The regional site for CI Visibility customers.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "us3.datadoghq.com".into(),
                    "us5.datadoghq.com".into(),
                    "ap1.datadoghq.com".into(),
                    "ap2.datadoghq.com".into(),
                    "uk1.datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "http-intake.logs".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "Full site DNS name.".into(),
                default_value: "http-intake.logs.datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "Any Datadog deployment.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "http-intake.logs".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.create_event".into(),
                vec![
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The regional site for customers.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "us3.datadoghq.com".into(),
                    "us5.datadoghq.com".into(),
                    "ap1.datadoghq.com".into(),
                    "ap2.datadoghq.com".into(),
                    "uk1.datadoghq.com".into(),
                    "datadoghq.eu".into(),
                    "ddog-gov.com".into(),
                    "us2.ddog-gov.com".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "event-management-intake".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "Full site DNS name.".into(),
                default_value: "event-management-intake.datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "Any Datadog deployment.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "event-management-intake".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.submit_log".into(),
                vec![
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The regional site for customers.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "us3.datadoghq.com".into(),
                    "us5.datadoghq.com".into(),
                    "ap1.datadoghq.com".into(),
                    "ap2.datadoghq.com".into(),
                    "uk1.datadoghq.com".into(),
                    "datadoghq.eu".into(),
                    "ddog-gov.com".into(),
                    "us2.ddog-gov.com".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "http-intake.logs".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "Full site DNS name.".into(),
                default_value: "http-intake.logs.datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "Any Datadog deployment.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "http-intake.logs".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.get_oidc_discovery_document".into(),
                vec![
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The regional site for Datadog customers.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "us3.datadoghq.com".into(),
                    "us5.datadoghq.com".into(),
                    "ap1.datadoghq.com".into(),
                    "ap2.datadoghq.com".into(),
                    "uk1.datadoghq.com".into(),
                    "datadoghq.eu".into(),
                    "ddog-gov.com".into(),
                    "us2.ddog-gov.com".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "app".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "Full site DNS name.".into(),
                default_value: "app.datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "Any Datadog deployment.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "app".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.create_on_call_page".into(),
                vec![
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.acknowledge_on_call_page".into(),
                vec![
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.escalate_on_call_page".into(),
                vec![
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.reroute_on_call_page".into(),
                vec![
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.resolve_on_call_page".into(),
                vec![
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
                ],
            ),
            (
                "v2.submit_product_analytics_event".into(),
                vec![
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The intake domain for the regional site.".into(),
                default_value: "browser-intake-datadoghq.com".into(),
                enum_values: vec![
                    "browser-intake-datadoghq.com".into(),
                    "browser-intake-us3-datadoghq.com".into(),
                    "browser-intake-us5-datadoghq.com".into(),
                    "browser-intake-ap1-datadoghq.com".into(),
                    "browser-intake-ap2-datadoghq.com".into(),
                    "browser-intake-uk1-datadoghq.com".into(),
                    "browser-intake-datadoghq.eu".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "Full site DNS name.".into(),
                default_value: "browser-intake-datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "Any Datadog deployment.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The subdomain where the API is deployed.".into(),
                default_value: "api".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ],
            ),
        ])
    };
}
