// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Cards
// SPDX-License-Identifier: Apache-2.0

//! Axum state and router for Simul8:Cards (`simul8/DESIGN.md` §2.1).

use std::collections::HashMap;
use std::sync::Arc;

use axum::routing::{get, post};
use uuid::Uuid;

use crate::handlers::AppState;

/// The simulator ids this family owns.
pub const SIMULATORS: &[&str] = &[
    "iso8583",
    "iso20022-card",
    "debit-rail",
    "wallet-token",
    "scheme",
];

/// The schema this family owns.
pub const SCHEMA: &str = "cards";

/// Build the service state.
///
/// # Errors
///
/// Returns the error from any boot step the shell surfaces.
pub async fn build_state(core: sentin8::shell::ServiceCore) -> anyhow::Result<AppState> {
    let workload_registry =
        match sentin8::auth::workload_registry::WorkloadMap::boot_load("simul8:cards").await {
            Ok(map) => map,
            Err(e) => {
                tracing::warn!(error = %e, "simul8-cards: workload registry unavailable at boot");
                sentin8::auth::workload_registry::WorkloadMap::boot_load_empty("simul8:cards")
            }
        };

    let runtime = simul8::runtime::SimulatorState {
        config: Arc::new(simul8::runtime::SimulatorConfig::new(
            "simul8:cards",
            simul8::contracts::SimulatorFamily::Cards,
            SIMULATORS,
            SCHEMA,
        )
            .declaring(simul8::contracts::ProviderConfigDeclaration {
                provider_kind: "card_network".to_string(),
                config_keys: vec!["base_url".to_string()],
                target: "payments.integrations.base_url".to_string(),
                description: "A payments integration base URL pointing at the simulator".to_string(),
            })),
        pool: core.pool.clone(),
        shell_config: core.config.clone(),
        workload_registry,
        policy: core.admin.policy.clone(),
        admin: core.admin.clone(),
        scenarios: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        opt_ins: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
    };

    let env_id = std::env::var("SIMUL8_CARDS_ENV_ID")
        .ok()
        .and_then(|v| Uuid::parse_str(v.trim()).ok());

    // Load this environment's opt-in at boot (best effort; the
    // enabled rows below remain the gate authority).
    simul8::runtime::boot_load_opt_in(&runtime, env_id).await;

    Ok(AppState { runtime, env_id })
}

/// Add this service's routes onto the shell-provided router.
pub fn routes(router: axum::Router<AppState>) -> axum::Router<AppState> {
    router
        .route("/v1/health", get(crate::handlers::health))
        // CARD-1: the card network's ISO 8583 flow.
        .route("/v1/iso8583/authorise", post(crate::card_endpoints::iso8583_authorise))
        // CARD-2: the ISO 20022 caaa card flow.
        .route("/v1/iso20022/authorise", post(crate::card_endpoints::iso20022_authorise))
        // CARD-3: the scheme debit rail.
        .route("/v1/debit/authorise", post(crate::card_endpoints::debit_authorise))
        // CARD-4: the EMV token service provider.
        .route("/v1/wallet-token/issue", post(crate::card_endpoints::wallet_token_issue))
        // PAY-1: the receiving scheme acknowledgement.
        .route("/v1/scheme/acknowledge", post(crate::card_endpoints::scheme_acknowledge))
        .merge(simul8::runtime::management_routes(axum::Router::new()))
        .route(
            "/v1/admin/policy-sets",
            get(sentin8::shield::admin::list_policy_sets::<AppState>),
        )
        .route(
            "/v1/admin/policy-sets/{name}",
            get(sentin8::shield::admin::get_policy_set::<AppState>)
                .put(sentin8::shield::admin::put_policy_set::<AppState>)
                .delete(sentin8::shield::admin::delete_policy_set::<AppState>),
        )
        .route(
            "/v1/admin/policy-sets/{name}/test",
            post(sentin8::shield::admin::test_policy_set::<AppState>),
        )
}
