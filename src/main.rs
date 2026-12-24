// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Cards
// SPDX-License-Identifier: Apache-2.0

//! Simul8:Cards - the card network and issuer-side outside world.
//!
//! Design: DESIGN.md; design of record: design/sentin8-simul8-simulators-design.md.

use utoipa::OpenApi;

#[allow(dead_code)]
mod card_endpoints;
#[allow(dead_code)]
mod card_transaction_simulator;
#[allow(dead_code)]
mod debit_rail_simulator;
mod handlers;
mod openapi;
mod registration;
mod server;
#[allow(dead_code)]
mod iso8583_simulator;
#[allow(dead_code)]
mod iso8583_wire;
#[allow(dead_code)]
mod scheme_simulator;
#[allow(dead_code)]
mod wallet_token_simulator;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    sentin8::shell::serve(
        sentin8::shell::Sentin8Shell::new("simul8:cards", "SIMUL8_CARDS")
            .with_registration(registration::print)
            .with_state(server::build_state)
            .with_own_health()
            .with_router(|router, _state| server::routes(router))
            .with_openapi(openapi::CardsOpenApi::openapi()),
    )
    .await
}
