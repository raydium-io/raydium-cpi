use anchor_lang::prelude::*;
use raydium_launch_cpi::states::{creator_fee_vault, platform_fee_vault};

#[test]
fn fee_vaults_use_the_prefixed_seeds() {
    let owner = Pubkey::new_from_array([1; 32]);
    let quote_mint = Pubkey::new_from_array([2; 32]);
    let derive = |prefix: &[u8]| {
        Pubkey::find_program_address(
            &[prefix, owner.as_ref(), quote_mint.as_ref()],
            &raydium_launch_cpi::ID,
        )
        .0
    };
    assert_eq!(
        platform_fee_vault(&owner, &quote_mint),
        derive(b"platform_fee_vault_seed")
    );
    assert_eq!(
        creator_fee_vault(&owner, &quote_mint),
        derive(b"creator_fee_vault_seed")
    );
}
