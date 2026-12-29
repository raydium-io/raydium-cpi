use anchor_lang::{prelude::*, ToAccountMetas};
#[test]
fn collect_creator_fee_metas() {
    let k: Vec<Pubkey> = (0..15u8)
        .map(|i| Pubkey::new_from_array([i + 1; 32]))
        .collect();
    let m = raydium_cpmm_cpi::accounts::CollectCreatorFee {
        creator: k[0],
        authority: k[1],
        pool_state: k[2],
        amm_config: k[3],
        token_0_vault: k[4],
        token_1_vault: k[5],
        vault_0_mint: k[6],
        vault_1_mint: k[7],
        creator_token_0: k[8],
        creator_token_1: k[9],
        token_0_program: k[10],
        token_1_program: k[11],
        associated_token_program: k[12],
        system_program: k[13],
        creator_fee_share: k[14],
    }
    .to_account_metas(None);
    assert_eq!(m.iter().map(|a| a.pubkey).collect::<Vec<_>>(), k);
    let w: Vec<usize> = m
        .iter()
        .enumerate()
        .filter(|(_, a)| a.is_writable)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(w, [0, 2, 4, 5, 8, 9]);
}
