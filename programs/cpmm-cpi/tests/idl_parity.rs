use anchor_lang::{prelude::*, Discriminator, ToAccountMetas};
use raydium_cpmm_cpi::{accounts, instruction};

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
fn initialize_v2_matches_the_idl() {
    let metas = accounts::InitializeV2 {
        creator: key(0),
        amm_config: key(1),
        authority: key(2),
        pool_state: key(3),
        token_0_mint: key(4),
        token_1_mint: key(5),
        lp_mint: key(6),
        creator_token_0: key(7),
        creator_token_1: key(8),
        creator_lp_token: key(9),
        token_0_vault: key(10),
        token_1_vault: key(11),
        create_pool_fee: key(12),
        observation_state: key(13),
        token_program: key(14),
        token_0_program: key(15),
        token_1_program: key(16),
        associated_token_program: key(17),
        system_program: key(18),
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
        (true, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::InitializeV2::DISCRIMINATOR,
        [67, 153, 175, 39, 218, 16, 38, 32],
    );
}

#[test]
fn collect_creator_fee_permissionless_matches_the_idl() {
    let metas = accounts::CollectCreatorFeePermissionless {
        payer: key(0),
        creator: key(1),
        authority: key(2),
        pool_state: key(3),
        token_0_vault: key(4),
        token_1_vault: key(5),
        vault_0_mint: key(6),
        vault_1_mint: key(7),
        creator_token_0: key(8),
        creator_token_1: key(9),
        token_0_program: key(10),
        token_1_program: key(11),
        associated_token_program: key(12),
        system_program: key(13),
        amm_config: key(14),
        creator_fee_share: key(15),
    }
    .to_account_metas(None);
    let flags = [
        (true, true),
        (false, false),
        (false, false),
        (true, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
        (true, false),
        (true, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
        (false, false),
    ];
    check(
        metas,
        &flags,
        instruction::CollectCreatorFeePermissionless::DISCRIMINATOR,
        [202, 202, 34, 83, 226, 122, 145, 229],
    );
}
