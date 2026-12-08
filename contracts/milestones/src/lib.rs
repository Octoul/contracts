#![no_std]
//! Octoul milestones contract.
//!
//! Binds construction payment milestones to the exact document set version they were built
//! against and to their field evidence. Records are append-only and there is no admin key.
//! See `docs/architecture.md` for the planned entry points.

use soroban_sdk::{contract, contractimpl, Env};

mod types;
pub use types::*;

/// Semantic version of the contract interface, bumped on every breaking change.
pub const INTERFACE_VERSION: u32 = 0;

#[contract]
pub struct MilestonesContract;

#[contractimpl]
impl MilestonesContract {
    /// Returns the interface version so clients can check compatibility.
    pub fn version(_env: Env) -> u32 {
        INTERFACE_VERSION
    }
}

mod test;
