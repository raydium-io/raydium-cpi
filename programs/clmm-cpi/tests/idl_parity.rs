use anchor_lang::{prelude::*, Discriminator, ToAccountMetas};
use raydium_clmm_cpi::{accounts, instruction};

/// Expected values come from the IDL of the deployed program.
fn check(metas: Vec<AccountMeta>, flags: &[(bool, bool)], discriminator: &[u8], expected: [u8; 8]) {
    let actual: Vec<_> = metas.iter().map(|m| (m.is_writable, m.is_signer)).collect();
    assert_eq!(actual, flags);
    let keys: Vec<_> = metas
        .iter()
        .map(|m| m.pubkey.to_bytes()[0] as usize)
        .collect();
    assert_eq!(keys, (0..metas.len()).collect::<Vec<_>>());
    assert_eq!(discriminator, expected);
}

fn key(i: u8) -> Pubkey {
    Pubkey::new_from_array([i; 32])
}

#[test]
fn create_customizable_pool_matches_the_idl() {
    let metas = accounts::CreateCustomizablePool {
        pool_creator: key(0),
        amm_config: key(1),
        pool_state: key(2),
        token_mint_0: key(3),
        token_mint_1: key(4),
        token_vault_0: key(5),
        token_vault_1: key(6),
        observation_state: key(7),
        tick_array_bitmap: key(8),
        token_program_0: key(9),
        token_program_1: key(10),
        system_program: key(11),
        rent: key(12),
    }
    .to_account_metas(None);
    let flags = [
        (true, true),
        (false, false),
        (true, false),
        (false, false),
        (false, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::CreateCustomizablePool::DISCRIMINATOR,
        [43, 68, 212, 167, 89, 47, 164, 1],
    );
}

#[test]
fn create_customizable_pool_v2_matches_the_idl() {
    let metas = accounts::CreateCustomizablePoolV2 {
        payer: key(0),
        pool_creator: key(1),
        amm_config: key(2),
        pool_state: key(3),
        token_mint_0: key(4),
        token_mint_1: key(5),
        token_vault_0: key(6),
        token_vault_1: key(7),
        observation_state: key(8),
        tick_array_bitmap: key(9),
        token_program_0: key(10),
        token_program_1: key(11),
        system_program: key(12),
        rent: key(13),
    }
    .to_account_metas(None);
    let flags = [
        (true, true),
        (false, false),
        (false, false),
        (true, false),
        (false, false),
        (false, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::CreateCustomizablePoolV2::DISCRIMINATOR,
        [29, 172, 106, 188, 103, 45, 70, 100],
    );
}

#[test]
fn open_limit_order_matches_the_idl() {
    let metas = accounts::OpenLimitOrder {
        payer: key(0),
        pool_state: key(1),
        tick_array: key(2),
        limit_order_nonce: key(3),
        limit_order: key(4),
        input_token_account: key(5),
        output_token_account: key(6),
        input_vault: key(7),
        output_vault: key(8),
        input_vault_mint: key(9),
        output_vault_mint: key(10),
        input_token_program: key(11),
        system_program: key(12),
    }
    .to_account_metas(None);
    let flags = [
        (true, true),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::OpenLimitOrder::DISCRIMINATOR,
        [157, 32, 218, 183, 71, 29, 18, 147],
    );
}

#[test]
fn increase_limit_order_matches_the_idl() {
    let metas = accounts::IncreaseLimitOrder {
        owner: key(0),
        pool_state: key(1),
        tick_array: key(2),
        limit_order: key(3),
        input_token_account: key(4),
        input_vault: key(5),
        input_vault_mint: key(6),
        input_token_program: key(7),
    }
    .to_account_metas(None);
    let flags = [
        (false, true),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::IncreaseLimitOrder::DISCRIMINATOR,
        [177, 144, 89, 236, 250, 186, 125, 99],
    );
}

#[test]
fn decrease_limit_order_matches_the_idl() {
    let metas = accounts::DecreaseLimitOrder {
        owner: key(0),
        pool_state: key(1),
        tick_array: key(2),
        limit_order: key(3),
        input_token_account: key(4),
        output_token_account: key(5),
        input_vault: key(6),
        output_vault: key(7),
        input_vault_mint: key(8),
        output_vault_mint: key(9),
        token_program: key(10),
        token_program_2022: key(11),
    }
    .to_account_metas(None);
    let flags = [
        (false, true),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::DecreaseLimitOrder::DISCRIMINATOR,
        [117, 157, 60, 103, 66, 49, 163, 0],
    );
}

#[test]
fn settle_limit_order_matches_the_idl() {
    let metas = accounts::SettleLimitOrder {
        signer: key(0),
        pool_state: key(1),
        tick_array: key(2),
        limit_order: key(3),
        output_token_account: key(4),
        output_vault: key(5),
        output_vault_mint: key(6),
        output_token_program: key(7),
    }
    .to_account_metas(None);
    let flags = [
        (false, true),
        (false, false),
        (false, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::SettleLimitOrder::DISCRIMINATOR,
        [205, 78, 116, 33, 92, 105, 26, 96],
    );
}

#[test]
fn close_limit_order_matches_the_idl() {
    let metas = accounts::CloseLimitOrder {
        signer: key(0),
        rent_receiver: key(1),
        limit_order: key(2),
    }
    .to_account_metas(None);
    let flags = [(false, true), (true, false), (true, false)];
    check(
        metas,
        &flags,
        instruction::CloseLimitOrder::DISCRIMINATOR,
        [76, 124, 128, 15, 213, 87, 37, 250],
    );
}
