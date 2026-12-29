use core::mem::{offset_of, size_of};
use raydium_clmm_cpi::states::*;

/// Sizes and offsets include the 8-byte account discriminator.
#[test]
fn sizes_match_the_program() {
    assert_eq!(size_of::<ObservationState>() + 8, 4483);
    assert_eq!(size_of::<ObservationState>() + 8, ObservationState::LEN);
    assert_eq!(size_of::<PoolState>() + 8, 1544);
    assert_eq!(size_of::<TickArrayState>() + 8, 10240);
    assert_eq!(size_of::<TickState>(), TickState::LEN);
    assert_eq!(size_of::<DynamicFeeInfo>(), 80);
}

#[test]
fn moved_fields_have_the_program_offsets() {
    assert_eq!(offset_of!(ObservationState, observation_index) + 8, 17);
    assert_eq!(offset_of!(ObservationState, pool_id) + 8, 19);
    assert_eq!(offset_of!(ObservationState, observations) + 8, 51);
    assert_eq!(offset_of!(PoolState, fee_on) + 8, 390);
    assert_eq!(offset_of!(PoolState, recent_epoch) + 8, 1088);
    assert_eq!(offset_of!(PoolState, dynamic_fee_info) + 8, 1096);
    assert_eq!(offset_of!(TickState, order_phase), 116);
}
