#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Symbol, String, symbol_short, log};

// -------------------------
//  Data Structures
// -------------------------

#[contracttype]
#[derive(Clone)]
pub struct Voucher {
    pub id: u64,
    pub owner: String,
    pub amount: u64,
    pub is_redeemed: bool,
}

// Key for storing total voucher count
const COUNT_VOUCHER: Symbol = symbol_short!("V_COUNT");

// -------------------------
//  Contract Definition
// -------------------------

#[contract]
pub struct TokenVoucherSystem;

#[contractimpl]
impl TokenVoucherSystem {
    /// Function 1: Issue a new token-backed voucher
    pub fn issue_voucher(env: Env, owner: String, amount: u64) -> u64 {
        let mut count: u64 = env.storage().instance().get(&COUNT_VOUCHER).unwrap_or(0);
        count += 1;

        let voucher = Voucher {
            id: count,
            owner: owner.clone(),
            amount,
            is_redeemed: false,
        };

        // Composite key instead of `format!`
        let key = (symbol_short!("VOUCHER"), count);

        env.storage().instance().set(&key, &voucher);
        env.storage().instance().set(&COUNT_VOUCHER, &count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Voucher Issued: ID={}, Owner={}, Amount={}", count, owner, amount);

        count
    }

    /// Function 2: Redeem a voucher (mark as used)
    pub fn redeem_voucher(env: Env, voucher_id: u64) {
        let key = (symbol_short!("VOUCHER"), voucher_id);
        let mut voucher: Voucher = env.storage().instance().get(&key).unwrap_or_else(|| panic!("Voucher not found"));

        if voucher.is_redeemed {
            panic!("Voucher already redeemed!");
        }

        voucher.is_redeemed = true;
        env.storage().instance().set(&key, &voucher);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Voucher Redeemed: ID={}, Owner={}", voucher_id, voucher.owner);
    }

    /// Function 3: View details of a specific voucher
    pub fn view_voucher(env: Env, voucher_id: u64) -> Voucher {
        let key = (symbol_short!("VOUCHER"), voucher_id);
        env.storage().instance().get(&key).unwrap_or_else(|| panic!("Voucher not found"))
    }

    /// Function 4: Get total number of vouchers issued
    pub fn total_vouchers(env: Env) -> u64 {
        env.storage().instance().get(&COUNT_VOUCHER).unwrap_or(0)
    }
}
