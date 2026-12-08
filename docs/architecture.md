# Architecture

Status: draft, to be settled in ADR 0001 during week 1 of the sprint.

## Components

```text
 Contractor / Supervisor / Client  (passkey smart accounts, no XLM)
            │
            ▼
   Octoul app (Next.js) ──► relayer (OpenZeppelin Channels, pays fees)
            │                         │
            ▼                         ▼
   Octoul milestones contract ◄──► Trustless Work multi-release escrow (USDC)
   (this repository)                (audited, not written by Octoul)
            │
            ▼
   Contract events ──► Octoul API indexer ──► public verifier and timeline
```

## What lives on chain

| Stored | Not stored |
|---|---|
| SHA-256 of each document set version and its ISO 19650 state | IFC files, drawings, photos |
| Evidence hashes per milestone submission | Personal data |
| Certification or rejection, with a reason hash | Prices or contract terms |
| Escrow address and milestone index | Any admin key |

## Planned entry points

Each transition calls `require_auth` on the address holding the role that owns it, and emits an event so the full record can be rebuilt from the ledger.

| Entry point | Role | Effect |
|---|---|---|
| `register_project` | Client | Creates a project with its client, contractor and supervisor addresses |
| `add_document_version` | Contractor | Anchors a document set hash in `WorkInProgress` |
| `set_document_state` | Owner of the transition | Moves a version through Shared, Published, Archived |
| `add_milestone` | Client | Binds a milestone to a Published version and to an escrow milestone index |
| `submit_milestone` | Contractor | Records evidence hashes; allowed again after a rejection |
| `certify_milestone` | Supervisor | Certifies and approves the escrow milestone in the same transaction |
| `reject_milestone` | Supervisor | Rejects with a reason hash |

Release stays in the escrow: the client signs the Trustless Work release, so the human final authorization is never delegated to Octoul.

## Invariants

1. A milestone can only be certified against a Published document version.
2. No role can perform another role's transition.
3. Records are append-only: nothing is overwritten or deleted, and there is no upgrade or admin key.
