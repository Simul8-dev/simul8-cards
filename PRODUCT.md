# Simul8:Cards - the card network, scheme and token service provider

The outside-world card protocols an environment needs to authorise and settle
card purchases without a live network.

## What it stands in for

- **The card network's ISO 8583 authorization flow** - `0100`/`0110`, the 1987
  bitmap wire format, response codes `00`/`51`/`62`/`41`/`91`
- **The ISO 20022 `caaa` acceptor flow** - `caaa.001`..`caaa.004` XML with a
  business application header
- **The scheme debit rail** - `002000` processing code, `0100`/`0110`
- **The EMV token service provider** - token request, token reference, payment
  account reference, lifecycle transitions
- **The receiving scheme acknowledgement** - `pacs.008`/`pacs.002`/`pacs.004`

## How an environment adopts it

A payments integration or core version whose `base_url` is the simulator's
endpoint. The bank's authorisation switch, its ISO 20022 card flow, its debit
rail, and its wallet tokenisation each reach the simulator exactly as they
reach a real network.

## What it guarantees

Everything is deterministic: the same request yields the same bytes, and a
malformed ISO 8583 message is refused rather than repaired. Scenes cover
approve, partial approval, decline, invalid card and a timeout - each a named
script, not a random branch.

## Full documentation

- [Architecture (DDD)](design)
- [Business rules (BRD)](business)
- [Security](security)
- [Overview (repo README)](/docs/reference/cards/)
