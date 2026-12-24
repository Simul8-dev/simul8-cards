// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Cards
// SPDX-License-Identifier: Apache-2.0

//! The router the service builds must not panic on an overlapping route.

#[test]
fn the_router_builds_without_panicking() {
    let router = simul8_cards_server::server::routes(axum::Router::new());
    let _ = router;
}
