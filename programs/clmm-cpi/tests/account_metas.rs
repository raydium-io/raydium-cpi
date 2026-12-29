use anchor_lang::{prelude::*, ToAccountMetas};
#[test]
fn collect_remaining_rewards_metas() {
    let k: Vec<Pubkey> = (0..8u8)
        .map(|i| Pubkey::new_from_array([i + 1; 32]))
        .collect();
    let m = raydium_clmm_cpi::accounts::CollectRemainingRewards {
        reward_funder: k[0],
        funder_token_account: k[1],
        pool_state: k[2],
        reward_token_vault: k[3],
        reward_vault_mint: k[4],
        token_program: k[5],
        token_program_2022: k[6],
        memo_program: k[7],
    }
    .to_account_metas(None);
    let w: Vec<usize> = m
        .iter()
        .enumerate()
        .filter(|(_, a)| a.is_writable)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(w, [1, 2, 3]);
}
