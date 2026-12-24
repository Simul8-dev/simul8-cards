# Simul8:Cards - Detailed Design Document

## 1. Scope & Context

Simul8:Cards owns the outside-world card protocols an environment talks to when
it issues, authorises and settles card payments (design of record
`../design/sentin8-simul8-simulators-design.md` §2.2). It owns the simulator
records, the scenario script store, the run log and the audit journal in
schema `cards`, and it owns the card wire formats.

It explicitly does NOT own:

| Concern | Owner |
|---|---|
| The authorisation decision and the switch logic | bank8:payments |
| Card issuance, holds, limits | bank8:payments / bank8:ledger |
| Token provisioning policy and the token vault | bank8:payments |
| The environment's provider address configuration | the environment (Sentin8:Sys config) |

### System Context

```mermaid
graph TD
    ENV["environment config (provider rows)"] -->|"provider base_url"| C["Simul8:Cards"]
    BANK["bank8:payments"] -->|"ISO 8583 / ISO 20022 / HTTP"| C
    C --> DB[("PostgreSQL schema `cards`")]
    C --> BUS["Sentin8:Bus (outbox)"]
```

## 2. Runtime Architecture

### Component view

```mermaid
graph TD
    subgraph "simul8-cards"
        R["server::routes"] --> E["card_endpoints"]
        E --> I8["iso8583_simulator"]
        E --> I2["card_transaction_simulator"]
        E --> DR["debit_rail_simulator"]
        E --> WT["wallet_token_simulator"]
        E --> SC["scheme_simulator"]
        I8 --> W["iso8583_wire"]
        DR --> W
        E --> H["handlers::record_simulated"]
        H --> RT["simul8::runtime"]
    end
    RT --> DB[("cards.* tables")]
```

### Request lifecycle

```mermaid
sequenceDiagram
    participant Bank as bank8:payments
    participant C as Simul8:Cards
    participant DB as cards schema
    Bank->>C: POST /v1/iso8583/authorise
    C->>C: parse scene, build request/response wire
    C->>DB: INSERT cards.runs (request, response, outcome)
    DB-->>C: run id
    C-->>Bank: 200 { response_code, response_wire, run_id }
```

## 3. Data Model

```mermaid
erDiagram
    SIMULATORS {
        uuid id PK
        uuid env_id
        text simulator
        boolean enabled
    }
    SCENARIOS {
        uuid id PK
        uuid env_id
        text simulator
        jsonb script
    }
    RUNS {
        uuid id PK
        uuid env_id
        text simulator
        jsonb request
        jsonb response
    }
    SIMULATORS ||--o{ RUNS : "records"
    SCENARIOS ||--o{ SIMULATORS : "scripts"
```

## 4. API Surface

| Endpoint | Party simulated | Auth |
|---|---|---|
| `POST /v1/iso8583/authorise` | Card network, ISO 8583 | M2M / caller token |
| `POST /v1/iso20022/authorise` | Card network, ISO 20022 `caaa` | M2M / caller token |
| `POST /v1/debit/authorise` | Scheme debit rail | M2M / caller token |
| `POST /v1/wallet-token/issue` | EMV token service provider | M2M / caller token |
| `POST /v1/scheme/acknowledge` | Receiving scheme | M2M / caller token |
| `GET /v1/health` | - | public |

## 5. Cross-Cutting Concerns

- **Tenant isolation**: RLS `ENABLE` + `FORCE` on every table with
  `sentin8_context_initialized() AND env_id = sentin8_current_env_id()`.
- **Run recording**: every simulated interaction writes one `cards.runs` row and
  one `cards.audit_journal` row.
- **Determinism**: pure functions; no clock, no randomness.

## 6. Failure Modes & Recovery

- An unknown scene word is refused 422.
- A malformed ISO 8583 value is refused 422 with the codec's message.
- A run-record failure logs and returns a nil run id (the caller still sees the
  simulation answer).

## 7. Concurrency & Performance Model

The protocol functions are pure and lock-free; the only shared state is the
pool and the scenario/opt-in cache from `simul8::runtime`.

## 8. Invariants, Insecure-Defaults Rejected, Unsafe Rationale

1. No protocol function reads the clock or randomness.
2. The wire decoder never repairs a malformed message.
3. A token transition outside the specification's table is refused.
4. No table has RLS without `FORCE`.

## 9. Testing Strategy

The unit tests exercise every codec and script (61 tests): wire round-trips,
each scene's response code, ISO 20022 XML validation, token lifecycle, and the
scheme acknowledgement validator.

## 10. Open Questions

- The scheme services' real protocol surface (Visa DPS, MDES) is deferred.
