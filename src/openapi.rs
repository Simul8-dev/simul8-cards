// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Cards
// SPDX-License-Identifier: Apache-2.0

//! OpenAPI spec assembly for Simul8:Cards.

use utoipa::OpenApi;

/// The OpenAPI document for this service.
#[derive(OpenApi)]
#[openapi(
    info(title = "Simul8:Cards", version = "1.0.0"),
    paths(crate::handlers::health, crate::card_endpoints::iso8583_authorise,
        crate::card_endpoints::iso20022_authorise, crate::card_endpoints::debit_authorise,
        crate::card_endpoints::wallet_token_issue, crate::card_endpoints::scheme_acknowledge)
)]
pub struct CardsOpenApi;

/// Dump the OpenAPI document as JSON (for the registration printer).
#[must_use]
pub fn dump() -> serde_json::Value {
    serde_json::to_value(CardsOpenApi::openapi()).unwrap_or(serde_json::Value::Null)
}
