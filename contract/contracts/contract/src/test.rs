#![cfg(test)]

use super::*;
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{token, Env};

fn create_token(env: &Env, admin: &Address) -> Address {
    let token_id = env.register_stellar_asset_contract(admin.clone());
    let sac = token::StellarAssetClient::new(env, &token_id);
    sac.mint(admin, &1000000);
    token_id
}

#[test]
fn test_create_fund() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);

    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();
    let unlock = now + 1000;

    let fund_id = client.create_fund(&creator, &beneficiary, &token_id, &500i128, &unlock);
    assert_eq!(fund_id, 1);

    let fund = client.get_fund(&fund_id);
    assert_eq!(fund.creator, creator);
    assert_eq!(fund.beneficiary, beneficiary);
    assert_eq!(fund.token, token_id);
    assert_eq!(fund.amount, 500);
    assert_eq!(fund.unlock_timestamp, unlock);
    assert!(!fund.withdrawn);
}

#[test]
fn test_create_fund_increments_id() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();

    let id1 = client.create_fund(&creator, &beneficiary, &token_id, &100i128, &(now + 100));
    let id2 = client.create_fund(&creator, &beneficiary, &token_id, &200i128, &(now + 200));
    let id3 = client.create_fund(&creator, &beneficiary, &token_id, &300i128, &(now + 300));

    assert_eq!(id1, 1);
    assert_eq!(id2, 2);
    assert_eq!(id3, 3);
}

#[test]
fn test_withdraw_success() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();
    let unlock = now + 1000;

    let fund_id = client.create_fund(&creator, &beneficiary, &token_id, &500i128, &unlock);
    env.ledger().set_timestamp(unlock + 1);

    client.withdraw(&beneficiary, &fund_id);

    let fund = client.get_fund(&fund_id);
    assert!(fund.withdrawn);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn test_withdraw_wrong_person() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();
    let unlock = now + 1000;

    let fund_id = client.create_fund(&creator, &beneficiary, &token_id, &500i128, &unlock);
    env.ledger().set_timestamp(unlock + 1);

    // Creator tries to withdraw (not the beneficiary)
    client.withdraw(&creator, &fund_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_withdraw_before_unlock() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();
    let unlock = now + 1000;

    let fund_id = client.create_fund(&creator, &beneficiary, &token_id, &500i128, &unlock);

    // Withdraw before unlock time
    client.withdraw(&beneficiary, &fund_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_double_withdraw() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();
    let unlock = now + 1000;

    let fund_id = client.create_fund(&creator, &beneficiary, &token_id, &500i128, &unlock);
    env.ledger().set_timestamp(unlock + 1);

    client.withdraw(&beneficiary, &fund_id);

    // Second withdraw should fail
    client.withdraw(&beneficiary, &fund_id);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_get_nonexistent_fund() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    client.get_fund(&999);
}

#[test]
fn test_get_funds_by_creator_multiple_beneficiaries() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let beneficiary2 = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();

    let id1 = client.create_fund(&creator, &beneficiary, &token_id, &100i128, &(now + 100));
    let id2 = client.create_fund(&creator, &beneficiary2, &token_id, &200i128, &(now + 200));

    let funds = client.get_funds_by_creator(&creator);
    assert_eq!(funds.len(), 2);
    assert_eq!(funds.get(0).unwrap().id, id1);
    assert_eq!(funds.get(1).unwrap().id, id2);
    assert_eq!(funds.get(0).unwrap().amount, 100);
    assert_eq!(funds.get(1).unwrap().amount, 200);
}

#[test]
fn test_get_funds_by_beneficiary_multiple_funds() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();

    let id1 = client.create_fund(&creator, &beneficiary, &token_id, &100i128, &(now + 100));
    let id2 = client.create_fund(&creator, &beneficiary, &token_id, &200i128, &(now + 200));

    let funds = client.get_funds_by_beneficiary(&beneficiary);
    assert_eq!(funds.len(), 2);
    assert_eq!(funds.get(0).unwrap().id, id1);
    assert_eq!(funds.get(1).unwrap().id, id2);
}

#[test]
fn test_get_funds_by_creator_empty() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);

    let random = Address::generate(&env);
    let funds = client.get_funds_by_creator(&random);
    assert_eq!(funds.len(), 0);
}

#[test]
fn test_get_funds_by_beneficiary_empty() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);

    let random = Address::generate(&env);
    let funds = client.get_funds_by_beneficiary(&random);
    assert_eq!(funds.len(), 0);
}

#[test]
fn test_full_flow() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();
    let unlock = now + 5000;

    // Create fund
    let fund_id = client.create_fund(&creator, &beneficiary, &token_id, &1000i128, &unlock);

    // Verify initial state
    let fund = client.get_fund(&fund_id);
    assert_eq!(fund.amount, 1000);
    assert!(!fund.withdrawn);

    // Verify creator can see it
    let creator_funds = client.get_funds_by_creator(&creator);
    assert_eq!(creator_funds.len(), 1);

    // Verify beneficiary can see it
    let beneficiary_funds = client.get_funds_by_beneficiary(&beneficiary);
    assert_eq!(beneficiary_funds.len(), 1);

    // Jump past unlock
    env.ledger().set_timestamp(unlock + 1);

    // Withdraw
    client.withdraw(&beneficiary, &fund_id);

    // Verify withdrawn state
    let fund = client.get_fund(&fund_id);
    assert!(fund.withdrawn);
}

#[test]
fn test_withdraw_at_exact_unlock_time() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token_id = create_token(&env, &admin);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&creator, &10000);

    let contract_id = env.register(TrustFund, ());
    let client = TrustFundClient::new(&env, &contract_id);
    let now = env.ledger().timestamp();
    let unlock = now + 1000;

    let fund_id = client.create_fund(&creator, &beneficiary, &token_id, &500i128, &unlock);

    // Set time to exactly the unlock timestamp - should succeed (time >= unlock)
    env.ledger().set_timestamp(unlock);

    client.withdraw(&beneficiary, &fund_id);

    let fund = client.get_fund(&fund_id);
    assert!(fund.withdrawn);
}
