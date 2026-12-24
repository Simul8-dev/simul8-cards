# Simul8:Cards - Business Requirements & Functionality

> Audience: product owners, business analysts, and anyone evaluating what
> Simul8:Cards **does for the business**. For architecture read `README.md`;
> for wire-level detail read `DESIGN.md`.

## 1. Business Purpose

- Authorise card purchases through a simulated card network without a live
  network.
- Exercise the ISO 20022 card flow, the debit rail and the token service
  provider deterministically.
- Let an environment adopt a card simulator by pointing its provider
  configuration at it, unchanged.

## 2. Business Scope (What the Service Provides)

| Capability | What it does |
|---|---|
| ISO 8583 authorisation | Plays one scene of the card network's `0100`/`0110` flow |
| ISO 20022 card flow | Plays one `caaa.001`..`caaa.004` acceptor flow |
| Scheme debit rail | Plays the `002000` debit purchase flow |
| Wallet token issuance | Issues a token and payment account reference for a card |
| Scheme acknowledgement | Answers a `pacs.008` transfer with `pacs.002`/`pacs.004` |

### What the service does NOT own

| Concern | Owner |
|---|---|
| Authorisation decision and holds | bank8:payments |
| Card issuance and limits | bank8:payments / bank8:ledger |
| Token vault | bank8:payments |

## 3. Business Capabilities

| Area | Business rule |
|---|---|
| Scene fidelity | Each scene maps to the published response code |
| Determinism | The same request yields the same bytes |
| Recording | Every interaction is recorded and journaled |

## 4. Business Events (Outbound)

| Event | When it fires |
|---|---|
| `simul8:cards:authorisation:simulated` | An authorisation scene is played |
| `simul8:cards:token:issued` | A wallet token is issued |

## 5. Business Rules & Invariants

1. Every protocol function is deterministic.
2. A malformed message is refused, never repaired.
3. A deleted token never returns.
4. Every interaction is recorded.

## 6. Target-User Roles & Use Cases

| Persona | Use case |
|---|---|
| Bank developer | Prove the switch's decline/approve handling |
| QA engineer | Reproduce a settled or declined purchase |
| Operator | Script a decline scene for a test environment |

## 7. KPIs / Success Criteria

- A sandbox purchase is authorised end to end with no live network.
- A scripted decline is reproducible byte for byte.

## 8. Dependencies & Reliance on Other Services

| Reliance | Service |
|---|---|
| Store, RLS, outbox | PostgreSQL schema `cards` |
| Management surface | simul8::runtime |

## 9. Acceptance Criteria

1. Each of the five endpoints plays its scene and records a run.
2. The codec round-trips and refuses malformed input.
3. The token lifecycle refuses illegal transitions.

## 10. Open Business Questions

- Which scheme service surface (Visa DPS, MDES) the bank needs next.
