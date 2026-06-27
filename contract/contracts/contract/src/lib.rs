#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, contracterror, panic_with_error, Address, Env, Symbol,
    Vec, symbol_short,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotBeneficiary = 1,
    BeforeUnlock = 2,
    AlreadyWithdrawn = 3,
    NotFound = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fund {
    pub id: u64,
    pub creator: Address,
    pub beneficiary: Address,
    pub token: Address,
    pub amount: i128,
    pub unlock_timestamp: u64,
    pub withdrawn: bool,
}

#[contracttype]
pub enum DataKey {
    Fund(u64),
    CreatorFunds(Address),
    BeneficiaryFunds(Address),
    NextId,
}

const FUND_CREATED: Symbol = symbol_short!("fund_cr8d");
const FUND_WITHDRAWN: Symbol = symbol_short!("fund_wdrn");

#[contract]
pub struct TrustFund;

#[contractimpl]
#[allow(deprecated)]
impl TrustFund {
    pub fn create_fund(
        env: Env,
        creator: Address,
        beneficiary: Address,
        token: Address,
        amount: i128,
        unlock_timestamp: u64,
    ) -> u64 {
        creator.require_auth();

        let mut id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
        id += 1;

        let fund = Fund {
            id,
            creator: creator.clone(),
            beneficiary: beneficiary.clone(),
            token: token.clone(),
            amount,
            unlock_timestamp,
            withdrawn: false,
        };

        env.storage().persistent().set(&DataKey::Fund(id), &fund);
        env.storage().instance().set(&DataKey::NextId, &id);

        let mut creator_funds: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::CreatorFunds(creator.clone()))
            .unwrap_or(Vec::new(&env));
        creator_funds.push_back(id);
        env.storage()
            .persistent()
            .set(&DataKey::CreatorFunds(creator.clone()), &creator_funds);

        let mut beneficiary_funds: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::BeneficiaryFunds(beneficiary.clone()))
            .unwrap_or(Vec::new(&env));
        beneficiary_funds.push_back(id);
        env.storage()
            .persistent()
            .set(&DataKey::BeneficiaryFunds(beneficiary.clone()), &beneficiary_funds);

        soroban_sdk::token::Client::new(&env, &token)
            .transfer(&creator, &env.current_contract_address(), &amount);

        env.events().publish(
            (FUND_CREATED,),
            (id, fund.creator, fund.beneficiary, fund.token, fund.amount, fund.unlock_timestamp),
        );

        id
    }

    pub fn withdraw(env: Env, caller: Address, fund_id: u64) {
        caller.require_auth();

        let fund = env
            .storage()
            .persistent()
            .get::<_, Fund>(&DataKey::Fund(fund_id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound));

        if fund.beneficiary != caller {
            panic_with_error!(&env, Error::NotBeneficiary);
        }

        if fund.withdrawn {
            panic_with_error!(&env, Error::AlreadyWithdrawn);
        }

        if env.ledger().timestamp() < fund.unlock_timestamp {
            panic_with_error!(&env, Error::BeforeUnlock);
        }

        let mut updated = fund.clone();
        updated.withdrawn = true;
        env.storage()
            .persistent()
            .set(&DataKey::Fund(fund_id), &updated);

        soroban_sdk::token::Client::new(&env, &fund.token)
            .transfer(&env.current_contract_address(), &caller, &fund.amount);

        env.events().publish(
            (FUND_WITHDRAWN,),
            (fund_id, caller, fund.amount),
        );
    }

    pub fn get_fund(env: Env, fund_id: u64) -> Fund {
        env.storage()
            .persistent()
            .get::<_, Fund>(&DataKey::Fund(fund_id))
            .unwrap_or_else(|| panic_with_error!(&env, Error::NotFound))
    }

    pub fn get_funds_by_creator(env: Env, creator: Address) -> Vec<Fund> {
        let fund_ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::CreatorFunds(creator))
            .unwrap_or(Vec::new(&env));
        let mut funds: Vec<Fund> = Vec::new(&env);
        for i in 0..fund_ids.len() {
            if let Some(fid) = fund_ids.get(i) {
                if let Some(fund) = env.storage().persistent().get::<_, Fund>(&DataKey::Fund(fid))
                {
                    funds.push_back(fund);
                }
            }
        }
        funds
    }

    pub fn get_funds_by_beneficiary(env: Env, beneficiary: Address) -> Vec<Fund> {
        let fund_ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&DataKey::BeneficiaryFunds(beneficiary))
            .unwrap_or(Vec::new(&env));
        let mut funds: Vec<Fund> = Vec::new(&env);
        for i in 0..fund_ids.len() {
            if let Some(fid) = fund_ids.get(i) {
                if let Some(fund) = env.storage().persistent().get::<_, Fund>(&DataKey::Fund(fid))
                {
                    funds.push_back(fund);
                }
            }
        }
        funds
    }
}

mod test;
