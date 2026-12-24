// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Cards
// SPDX-License-Identifier: Apache-2.0

//! # Simul8:Cards - the card network and issuer-side outside world
//!
//! Owns the outside-world card protocols the bank's card issuing and
//! authorisation switch talk to (design of record §2.2):
//!
//! - **CARD-1**: the card network's ISO 8583 authorisation flow (`0100`/`0110`,
//!   the 1987 bitmap wire format).
//! - **CARD-2**: the ISO 20022 `caaa` acceptor authorisation/completion flow
//!   (`caaa.001`..`caaa.004`).
//! - **CARD-3**: the scheme debit rail (`002000` processing code).
//! - **CARD-4**: the EMV token service provider (token request, token
//!   reference, payment account reference, lifecycle transitions).
//! - **PAY-1**: the receiving scheme acknowledgement (`pacs.002`/`pacs.004`).
//!
//! Everything here is deterministic: the same request yields the same bytes, so
//! a sandbox run is reproducible.
//!
//! Design reference: `simul8/DESIGN.md` and
//! `../design/sentin8-simul8-simulators-design.md` §2.2.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

/// The card scheme HTTP endpoints (CARD-1..5).
pub mod card_endpoints;
/// The ISO 20022 card transaction simulator (CARD-2).
pub mod card_transaction_simulator;
/// The scheme debit rail simulator (CARD-3).
pub mod debit_rail_simulator;
/// HTTP handlers: the management helpers and simulator endpoints.
pub mod handlers;
/// The ISO 8583 card network simulator (CARD-1).
pub mod iso8583_simulator;
/// The ISO 8583 wire encoder and decoder.
pub mod iso8583_wire;
/// OpenAPI spec assembly.
pub mod openapi;
/// Service self-registration declarations.
pub mod registration;
/// The outbound scheme simulator (PAY-1).
pub mod scheme_simulator;
/// Axum state construction and the router.
pub mod server;
/// The device wallet token simulator (CARD-4).
pub mod wallet_token_simulator;
