# Simul8:Cards

**Website: [simul8.sentin8.dev](https://simul8.sentin8.dev/)** - the product
pages, the per-service design of record, and the security model.

The card network, scheme and token service provider outside world (CARD-1..5).

## 1. Summary

Simul8:Cards serves the outside-world card protocols an environment needs to
authorise and settle card purchases without a live network:

- the **card network's ISO 8583 authorization flow** (`0100`/`0110`, the 1987
  bitmap wire format, response codes `00`/`51`/`62`/`41`/`91`);
- the **ISO 20022 `caaa` acceptor flow** (`caaa.001`..`caaa.004` XML with a
  business application header);
- the **scheme debit rail** (`002000` processing code, `0100`/`0110`);
- the **EMV token service provider** (token request, token reference, payment
  account reference, lifecycle transitions);
- the **receiving scheme acknowledgement** (`pacs.008`/`pacs.002`/`pacs.004`).

Everything is deterministic: the same request yields the same bytes.

## 2. Motivation

The bank's authorisation switch, its ISO 20022 card flow, its debit rail and
its wallet tokenisation each talk to a different outside party. None of those
parties exists in a sandbox, and the scripts that stood in for them lived
inside `bank8:payments` as test-only modules. Simul8:Cards is that outside
world as its own service, reached through the environment's provider
configuration exactly like a real network.

## 3. Architecture & High-Level Design

```mermaid
graph TD
    SW["bank8:payments authorisation switch"] -->|"ISO 8583 / HTTP"| I["/v1/iso8583/authorise"]
    C22["bank8:payments ISO 20022 card flow"] -->|"caaa XML"| T["/v1/iso20022/authorise"]
    DR["bank8:payments debit rail"] -->|"ISO 8583 debit"| D["/v1/debit/authorise"]
    WT["bank8:payments wallet tokenisation"] -->|"token request"| W["/v1/wallet-token/issue"]
    SCH["bank8:payments outbound scheme"] -->|"pacs.008"| S["/v1/scheme/acknowledge"]
    I --> RUN[("cards.runs")]
    T --> RUN
    D --> RUN
    W --> RUN
    S --> RUN
    OP["operator console / Dash"] --> MGMT["shared management surface"]
```

## 4. Key Traits and Data Structures

- **ISO 8583 codec** (`iso8583_wire`): a 4-digit MTI, a 16-hex primary bitmap,
  and the 1987 data elements this codec declares. Pure and deterministic; a
  malformed message is refused rather than repaired.
- **ISO 8583 scene** (`iso8583_simulator`): `Approve`, `PartialApproval`,
  `DeclineInsufficientAvailability`, `DeclineFrozenCard`, `DeclineLostCard`,
  `SlowResponse`, each mapping to one response code.
- **ISO 20022 card scene** (`card_transaction_simulator`): the same outcomes
  carried as `caaa` XML, with `format_amount` applying the currency's ISO 4217
  minor unit.
- **Debit rail** (`debit_rail_simulator`): the same ISO 8583 wire with the
  debit processing code and the debit response-code subset.
- **Wallet token** (`wallet_token_simulator`): `TokenState`,
  `TokenTransition`, the legal-transition table, and the deterministic token
  reference and payment account reference (both UUIDv5).
- **Scheme acknowledgement** (`scheme_simulator`): `SchemeChannel`
  (domestic/cross-border/real-time) and `SchemeAnswer`
  (ACSC/ACSP/PDNG/RJCT), plus the validator.

## 5. Rationale, Trade-offs, and Alternatives

- **Why the codec is pure**: the same request must always yield the same
  bytes, so a sandbox run is reproducible and a scripted scene is a real
  network transcript.
- **Why one service for the card family**: the ISO 8583 codec, the ISO 20022
  card flow, the debit rail and the wallet token provider are the same outside
  party family (the card scheme) and share the wire codec.
- **Why the scheme acknowledgement lives here**: the receiving scheme is the
  same outside party the card network is; the `pacs.008`/`pacs.002` pair is its
  answer to an outbound transfer.

## 6. Internal Implementation & Invariants

- Every protocol function is pure: no I/O, no clock, no randomness.
- The wire decoder refuses a malformed message (never repairs).
- The token lifecycle refuses a transition the specification does not admit
  (a deleted token never returns).
- Every interaction is recorded in the run log and audit journal.

## 7. Unresolved Questions / Future Designs

- The scheme services' real protocol surface (Visa DPS, MDES) is a separate
  story; this service carries the message shapes the bank's switch already
  speaks.
