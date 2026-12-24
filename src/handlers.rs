// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Cards
// SPDX-License-Identifier: Apache-2.0

//! Simul8:Cards handlers - the shared state, the run recorder and the health
//! probe. The protocol endpoints live in `card_endpoints`.

use axum::Json;
use uuid::Uuid;

/// The shared service state.
#[derive(Clone)]
pub struct AppState {
    /// The shared simulator runtime state.
    pub runtime: simul8::runtime::SimulatorState,
    /// The environment the protocol endpoints answer for.
    pub env_id: Option<Uuid>,
}

impl sentin8::shield::admin::HasPolicyAdmin for AppState {
    fn policy_admin(&self) -> &sentin8::shield::admin::SharedAdminState {
        &self.runtime.admin
    }
}

impl simul8::runtime::HasSimulatorState for AppState {
    fn simulator_state(&self) -> &simul8::runtime::SimulatorState {
        &self.runtime
    }
}

/// Record one simulated interaction in this family's run log and audit
/// journal. Returns the run id (nil when there is no environment to attribute
/// it to).
pub async fn record_simulated(
    state: &AppState,
    simulator: &str,
    request: serde_json::Value,
    response: serde_json::Value,
    outcome: &str,
) -> Uuid {
    let Some(env_id) = state.env_id else {
        return Uuid::nil();
    };
    match simul8::runtime::record_run(
        &state.runtime,
        env_id,
        simulator,
        None,
        &request,
        &response,
        outcome,
    )
    .await
    {
        Ok(id) => id,
        Err(e) => {
            tracing::warn!(error = ?e, simulator, "simul8-cards: run record failed");
            Uuid::nil()
        }
    }
}

/// `GET /v1/health` - liveness probe.
#[utoipa::path(get, path = "/v1/health", tag = "health",
    responses((status = 200, description = "Service is alive")))]
pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "simul8:cards",
        "version": sentin8::build_info::id(),
        "build": sentin8::build_info::build_hash(),
    }))
}
