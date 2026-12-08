# Octoul contracts

Octoul ties construction progress payments to the exact document set a milestone was built against, on Stellar.

The contractor submits a milestone with its field evidence. The supervisor (interventoría) certifies it, and that certification approves the matching milestone in a [Trustless Work](https://www.trustlesswork.com) escrow in the same transaction. The client then releases the payment. The supervisor and the client sign with passkeys and a relayer pays the fees, so no one on site handles a wallet, a seed phrase or crypto. Files never go on chain: only hashes, version identifiers and references.

## Status

Scaffolded. The Stellar Community Fund Instaward sprint starts on 4 January 2027; until then this repository holds the structure, the domain types and the architecture notes.

| Deliverable | What ships |
|---|---|
| D1 | Octoul milestone contract on Soroban: roles, document set versions, milestones and certifications, append-only, acting as the escrow's approver |
| D2 | Payments without wallets: Trustless Work multi-release escrow, passkey smart accounts and fee sponsorship through OpenZeppelin Channels, published as a reusable template |
| D3 | Public verifier (drop a file, compare its hash with the record on Stellar), signature timeline and an end to end demo on testnet |

Everything runs on Stellar testnet during the sprint.

## Layout

```text
.
├── contracts/
│   └── milestones/        # Octoul milestones contract (crate octoul-milestones)
│       └── src/
│           ├── lib.rs     # entry points
│           ├── types.rs   # roles, ISO 19650 states, milestones
│           └── test.rs
├── docs/
│   ├── architecture.md    # contract boundaries and planned entry points
│   └── adr/               # architecture decision records
├── Cargo.toml             # workspace, soroban-sdk version
└── rust-toolchain.toml    # stable Rust with the wasm32v1-none target
```

## Develop

Requirements: [rustup](https://rustup.rs) (it reads `rust-toolchain.toml` and installs the `wasm32v1-none` target) and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli) 27 or later.

```bash
cargo test                 # unit tests
stellar contract build     # builds target/wasm32v1-none/release/octoul_milestones.wasm
```

## Related repositories

- [`Octoul/app`](https://github.com/Octoul/app): web app with the role views and the public verifier.

## License

[Apache-2.0](LICENSE)
