//! Domain types shared by every entry point of the milestones contract.
//!
//! Files never go on chain: the contract stores hashes, version labels and references only.

use soroban_sdk::{contracttype, Address, BytesN, String};

/// Parties of a construction contract. Each role owns specific transitions.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    /// Pays for the works and releases each milestone payment (the human final authorization).
    Client,
    /// Builds the works and submits milestones with field evidence.
    Contractor,
    /// Site supervisor (interventoria): certifies or rejects milestones.
    Supervisor,
}

/// ISO 19650 information container states for a document set version.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocumentState {
    WorkInProgress,
    Shared,
    Published,
    Archived,
}

/// Lifecycle of a payment milestone.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MilestoneStatus {
    /// Created and bound to a Published document set version, waiting for evidence.
    Pending,
    /// Contractor submitted evidence hashes.
    Submitted,
    /// Supervisor certified it; the matching escrow milestone is approved.
    Certified,
    /// Supervisor rejected it with a reason; the contractor may resubmit.
    Rejected,
    /// Client released the payment from the escrow.
    Released,
}

/// A version of the document set (IFC model, drawings, specifications) a milestone is built against.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentVersion {
    /// SHA-256 of the file or bundle, computed off chain.
    pub hash: BytesN<32>,
    pub label: String,
    pub state: DocumentState,
}

/// A payment milestone and its link to the Trustless Work escrow.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Milestone {
    pub document_version: u32,
    pub status: MilestoneStatus,
    /// Address of the Trustless Work multi-release escrow.
    pub escrow: Address,
    /// Index of the matching milestone inside that escrow.
    pub escrow_index: u32,
}
