use anchor_lang::{prelude::*, Discriminator};
use core::mem::{offset_of, size_of};
use raydium_cpmm_cpi::states::*;

#[test]
fn layouts_match_the_program() {
    assert_eq!(size_of::<ObservationState>() + 8, ObservationState::LEN);
    assert_eq!(
        offset_of!(ObservationState, last_update_timestamp) + 8,
        4043
    );

    let config = AmmConfig {
        creator_fee_rate: 500,
        creator_fee_share_rate: 50_000,
        ..Default::default()
    };
    let mut data = AmmConfig::DISCRIMINATOR.to_vec();
    config.serialize(&mut data).unwrap();
    assert_eq!(data.len(), 236);
    assert_eq!(data[116..124], 50_000u64.to_le_bytes());
}
