#![no_main]
use libfuzzer_sys::fuzz_target;

mod target;

fuzz_target!(|data: target::Target| {
    fuzz_slotmap!(data, slotmap_fork_lmondada::HopSlotMap::<slotmap_fork_lmondada::DefaultKey, u32>);
});
