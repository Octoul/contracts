#![cfg(test)]

use super::*;
use soroban_sdk::Env;

#[test]
fn reports_interface_version() {
    let env = Env::default();
    let contract_id = env.register(MilestonesContract, ());
    let client = MilestonesContractClient::new(&env, &contract_id);

    assert_eq!(client.version(), INTERFACE_VERSION);
}
