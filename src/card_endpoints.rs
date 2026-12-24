// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Cards
// SPDX-License-Identifier: Apache-2.0

//! The card scheme simulator endpoints (CARD-1..5, `../design/sentin8-simul8-simulators-design.md`
//! §2.2).
//!
//! Each endpoint plays one outside party the bank talks to, using the
//! deterministic scripts moved out of `bank8:payments`:
//!
//! - `POST /v1/iso8583/authorise` - the card network's ISO 8583 flow (CARD-1)
//! - `POST /v1/iso20022/authorise` - the ISO 20022 `caaa` card flow (CARD-2)
//! - `POST /v1/debit/authorise` - the scheme debit rail (CARD-3)
//! - `POST /v1/wallet-token/issue` - the EMV token service provider (CARD-4)
//! - `POST /v1/scheme/acknowledge` - the receiving scheme acknowledgement (PAY-1)

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use crate::handlers::{record_simulated, AppState};

/// Map a scene word onto the ISO 8583 scene set.
fn iso_scene(word: &str) -> Option<crate::iso8583_simulator::Scene> {
    use crate::iso8583_simulator::Scene;
    match word.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "approve" | "approved" => Some(Scene::Approve),
        "partial" | "partial_approval" => Some(Scene::PartialApproval),
        "insufficient" | "decline_insufficient" => Some(Scene::DeclineInsufficientAvailability),
        "frozen" | "decline_frozen" => Some(Scene::DeclineFrozenCard),
        "lost" | "decline_lost" => Some(Scene::DeclineLostCard),
        "slow" | "timeout" => Some(Scene::SlowResponse),
        _ => None,
    }
}

/// Map a scene word onto the debit rail scene set (approve, insufficient,
/// frozen, slow - the debit rail has no lost card).
fn debit_scene(word: &str) -> Option<crate::debit_rail_simulator::Scene> {
    use crate::debit_rail_simulator::Scene;
    match word.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "approve" | "approved" => Some(Scene::Approve),
        "insufficient" | "decline_insufficient_funds" | "decline_insufficient" => {
            Some(Scene::DeclineInsufficientFunds)
        }
        "frozen" | "decline_frozen_card" | "decline_frozen" => Some(Scene::DeclineFrozenCard),
        "slow" | "slow_response" | "timeout" => Some(Scene::SlowResponse),
        _ => None,
    }
}

/// Read a string field from a JSON body with a fallback.
fn field(req: &Value, key: &str, fallback: &str) -> String {
    req.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(fallback)
        .to_string()
}

/// `POST /v1/iso8583/authorise` - play one ISO 8583 authorization scene (CARD-1).
///
/// # Errors
/// Returns 422 when the scene word is unknown or a value does not fit its
/// field.
#[utoipa::path(post, path = "/v1/iso8583/authorise", tag = "cards",
    request_body = serde_json::Value,
    responses((status = 200, description = "Authorization scene played"),
              (status = 422, description = "Unknown scene or malformed field")))]
pub async fn iso8583_authorise(
    State(state): State<AppState>,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Some(env_id) = state.env_id {
        if let Err((status, msg)) =
            simul8::runtime::gate_protocol(&state.runtime, env_id, "iso8583").await
        {
            return Err((status, msg));
        }
    }

    use crate::iso8583_simulator::{
        build_authorization_request, build_response, Authorization, MessageType,
    };
    let scene_word = field(&req, "scene", "approve");
    let scene = iso_scene(&scene_word)
        .ok_or((StatusCode::UNPROCESSABLE_ENTITY, format!("unknown scene '{scene_word}'")))?;
    let auth = Authorization {
        pan: field(&req, "pan", "4111111111111111"),
        amount_minor: field(&req, "amount_minor", "1000"),
        expiry: field(&req, "expiry", "2812"),
        local_transaction_time: field(&req, "local_transaction_time", "0101120000"),
        acceptor_id: field(&req, "acceptor_id", "MERCHANT0001"),
        currency_code: field(&req, "currency_code", "124"),
        reference: field(&req, "reference", "REF0001"),
    };
    let request = build_authorization_request(MessageType::AuthorizationRequest, &auth)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    let response = build_response(MessageType::AuthorizationRequest, &auth, scene.response_code())
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    let request_wire = request.encode();
    let response_wire = response.encode();
    let run_id = record_simulated(
        &state,
        "iso8583",
        req.clone(),
        json!({
            "response_code": scene.response_code().code(),
            "request_wire": request_wire,
            "response_wire": response_wire,
        }),
        "simulated",
    )
    .await;
    Ok(Json(json!({
        "simulator": "iso8583",
        "scene": scene_word,
        "response_code": scene.response_code().code(),
        "request_wire": request_wire,
        "response_wire": response_wire,
        "simulated": true,
        "run_id": run_id,
    })))
}

/// `POST /v1/iso20022/authorise` - play one ISO 20022 card transaction scene (CARD-2).
///
/// # Errors
/// Returns 422 when the scene word is unknown or the amount/currency is invalid.
#[utoipa::path(post, path = "/v1/iso20022/authorise", tag = "cards",
    request_body = serde_json::Value,
    responses((status = 200, description = "Card transaction scene played"),
              (status = 422, description = "Unknown scene or malformed field")))]
pub async fn iso20022_authorise(
    State(state): State<AppState>,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Some(env_id) = state.env_id {
        if let Err((status, msg)) =
            simul8::runtime::gate_protocol(&state.runtime, env_id, "iso20022-card").await
        {
            return Err((status, msg));
        }
    }

    use crate::card_transaction_simulator::{
        authorisation_request, authorisation_response, Header, Scene, Transaction,
        MSG_DEF_AUTHORISATION_REQUEST,
    };
    let scene_word = field(&req, "scene", "approve");
    let scene = Scene::parse(&scene_word)
        .ok_or((StatusCode::UNPROCESSABLE_ENTITY, format!("unknown scene '{scene_word}'")))?;
    let header = Header {
        biz_msg_idr: field(&req, "biz_msg_idr", "SIMUL8-MSG-1"),
        msg_def_idr: MSG_DEF_AUTHORISATION_REQUEST.to_string(),
        cre_dt: field(&req, "cre_dt", "2026-01-01T00:00:00Z"),
        from: field(&req, "from", "ACQUIRER"),
        to: field(&req, "to", "ISSUER"),
    };
    let txn = Transaction {
        reference: field(&req, "reference", "REF0001"),
        pan: field(&req, "pan", "4111111111111111"),
        amount: field(&req, "amount", "10.00"),
        currency: field(&req, "currency", "CAD"),
        acceptor_id: field(&req, "acceptor_id", "MERCHANT0001"),
    };
    let request_xml = authorisation_request(&header, &txn, scene)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
    let response_xml = authorisation_response(&header, &txn, scene, None)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
    let run_id = record_simulated(
        &state,
        "iso20022-card",
        req.clone(),
        json!({
            "response_code": scene.response_code(),
            "request_xml": request_xml,
            "response_xml": response_xml,
        }),
        "simulated",
    )
    .await;
    Ok(Json(json!({
        "simulator": "iso20022-card",
        "scene": scene.as_str(),
        "response_code": scene.response_code(),
        "request_xml": request_xml,
        "response_xml": response_xml,
        "simulated": true,
        "run_id": run_id,
    })))
}

/// `POST /v1/debit/authorise` - play one scheme debit rail scene (CARD-3).
///
/// # Errors
/// Returns 422 when the scene word is unknown or a value does not fit.
#[utoipa::path(post, path = "/v1/debit/authorise", tag = "cards",
    request_body = serde_json::Value,
    responses((status = 200, description = "Debit rail scene played"),
              (status = 422, description = "Unknown scene or malformed field")))]
pub async fn debit_authorise(
    State(state): State<AppState>,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Some(env_id) = state.env_id {
        if let Err((status, msg)) =
            simul8::runtime::gate_protocol(&state.runtime, env_id, "debit-rail").await
        {
            return Err((status, msg));
        }
    }

    use crate::debit_rail_simulator::{
        build_debit_authorization_request, build_debit_response, DebitAuthorization, MessageType,
    };
    let scene_word = field(&req, "scene", "approve");
    let scene = debit_scene(&scene_word)
        .ok_or((StatusCode::UNPROCESSABLE_ENTITY, format!("unknown scene '{scene_word}'")))?;
    let auth = DebitAuthorization {
        pan: field(&req, "pan", "4111111111111111"),
        amount_minor: field(&req, "amount_minor", "1000"),
        expiry: field(&req, "expiry", "2812"),
        local_transaction_time: field(&req, "local_transaction_time", "0101120000"),
        acceptor_id: field(&req, "acceptor_id", "MERCHANT0001"),
        currency_code: field(&req, "currency_code", "124"),
        reference: field(&req, "reference", "REF0001"),
    };
    let request = build_debit_authorization_request(&auth)
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    let response = build_debit_response(MessageType::AuthorizationRequest, &auth, scene.response_code())
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
    let request_wire = request.encode();
    let response_wire = response.encode();
    let run_id = record_simulated(
        &state,
        "debit-rail",
        req.clone(),
        json!({
            "response_code": scene.response_code().code(),
            "request_wire": request_wire,
            "response_wire": response_wire,
        }),
        "simulated",
    )
    .await;
    Ok(Json(json!({
        "simulator": "debit-rail",
        "scene": scene_word,
        "response_code": scene.response_code().code(),
        "request_wire": request_wire,
        "response_wire": response_wire,
        "simulated": true,
        "run_id": run_id,
    })))
}

/// `POST /v1/wallet-token/issue` - issue a device wallet token (CARD-4).
///
/// # Errors
/// Returns 422 when the card id is not a UUID.
#[utoipa::path(post, path = "/v1/wallet-token/issue", tag = "cards",
    request_body = serde_json::Value,
    responses((status = 200, description = "Token issued or refused"),
              (status = 422, description = "Malformed card id")))]
pub async fn wallet_token_issue(
    State(state): State<AppState>,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Some(env_id) = state.env_id {
        if let Err((status, msg)) =
            simul8::runtime::gate_protocol(&state.runtime, env_id, "wallet-token").await
        {
            return Err((status, msg));
        }
    }

    use crate::wallet_token_simulator::{issue_token, TokenRequest};
    let card_id = match req.get("card_id").and_then(|v| v.as_str()) {
        Some(s) => uuid::Uuid::parse_str(s.trim())
            .map_err(|_| (StatusCode::UNPROCESSABLE_ENTITY, "card_id must be a UUID".to_string()))?,
        None => uuid::Uuid::nil(),
    };
    let request = TokenRequest {
        token_requestor_id: field(&req, "token_requestor_id", "wallet.simul8"),
        device_type: field(&req, "device_type", "phone"),
        card_eligible: req.get("card_eligible").and_then(|v| v.as_bool()).unwrap_or(true),
    };
    let sequence = req.get("token_sequence").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let issuance = issue_token(card_id, &request, sequence);
    let outcome = if issuance.refusal.is_some() { "refused" } else { "issued" };
    let run_id = record_simulated(
        &state,
        "wallet-token",
        req.clone(),
        json!({
            "token_reference": issuance.token_reference,
            "payment_account_reference": issuance.payment_account_reference,
            "state": issuance.state,
            "refusal": issuance.refusal,
        }),
        outcome,
    )
    .await;
    Ok(Json(json!({
        "simulator": "wallet-token",
        "token_reference": issuance.token_reference,
        "payment_account_reference": issuance.payment_account_reference,
        "state": issuance.state,
        "refusal": issuance.refusal,
        "simulated": true,
        "run_id": run_id,
    })))
}

/// `POST /v1/scheme/acknowledge` - the receiving scheme acknowledgement (PAY-1).
///
/// # Errors
/// Returns 422 when the channel is unknown or the acknowledgement fails the
/// validator.
#[utoipa::path(post, path = "/v1/scheme/acknowledge", tag = "cards",
    request_body = serde_json::Value,
    responses((status = 200, description = "Acknowledgement produced"),
              (status = 422, description = "Unknown channel or invalid acknowledgement")))]
pub async fn scheme_acknowledge(
    State(state): State<AppState>,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Some(env_id) = state.env_id {
        if let Err((status, msg)) =
            simul8::runtime::gate_protocol(&state.runtime, env_id, "scheme").await
        {
            return Err((status, msg));
        }
    }

    use crate::scheme_simulator::{
        pacs002_ack, pacs004_return, pacs008_message, validate_ack, SchemeAnswer, SchemeChannel,
    };
    let channel_word = field(&req, "channel", "domestic");
    let channel = SchemeChannel::parse(&channel_word).ok_or((
        StatusCode::UNPROCESSABLE_ENTITY,
        format!("unknown scheme channel '{channel_word}'"),
    ))?;
    let answer_word = field(&req, "answer", "accepted");
    let answer = SchemeAnswer::parse(&answer_word).unwrap_or(SchemeAnswer::Accepted);
    let msg_id = field(&req, "msg_id", "MSG-1");
    let uetr = field(&req, "end_to_end_id", "E2E-1");
    let debtor_account = field(&req, "debtor_account", "ACCT-DEBTOR");
    let creditor_account = field(&req, "creditor_account", "ACCT-CREDITOR");
    let amount = field(&req, "amount", "10.00");
    let currency = field(&req, "currency", "CAD");
    let reason = field(&req, "reason", "AC04");

    let pacs008 = pacs008_message(
        channel,
        &msg_id,
        &uetr,
        &debtor_account,
        &creditor_account,
        &amount,
        &currency,
    );
    let pacs002 = pacs002_ack(channel, answer, &msg_id, &uetr, &amount, &currency);
    let pacs004 = pacs004_return(&msg_id, &uetr, &amount, &currency, &reason);
    validate_ack(&pacs002).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;

    let run_id = record_simulated(
        &state,
        "scheme",
        req.clone(),
        json!({ "pacs008": pacs008, "pacs002": pacs002, "pacs004": pacs004 }),
        "acknowledged",
    )
    .await;
    Ok(Json(json!({
        "simulator": "scheme",
        "channel": channel.as_str(),
        "answer": answer.status_code(),
        "pacs008": pacs008,
        "pacs002": pacs002,
        "pacs004": pacs004,
        "simulated": true,
        "run_id": run_id,
    })))
}
