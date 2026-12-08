# ADR 0001: Contract boundaries, passkey SDK and Trustless Work role mapping

- Status: proposed
- Date: 2026-12-07

## Context

Deliverable 1 needs a contract that acts as the approver of a Trustless Work multi-release escrow. Signing must work with passkey smart accounts and a fee sponsoring relayer. One question is open: whether every Trustless Work role can be held by a passkey smart account that authorizes through auth entries.

## Decision

To be taken after the week 1 spike on testnet. Candidate mapping:

| Trustless Work role | Holder |
|---|---|
| Service provider, receiver | Contractor |
| Approver | Octoul milestones contract (driven by the supervisor's certification) |
| Release signer | Client |
| Dispute resolver | Neutral party agreed by the parties (test account in the demo) |

## Consequences

To be written with the decision.
