//! Minimal C-ABI boundary for Flutter (`dart:ffi`), Android (NDK), and iOS (Swift).
//! Keeps ALL financial math strictly inside the shared pure-Rust engine.

use crate::{MobileLimits, MOBILE_SCHEMA_VERSION};

#[no_mangle]
pub extern "C" fn ps_mobile_schema_version() -> u32 {
    MOBILE_SCHEMA_VERSION
}

#[no_mangle]
pub extern "C" fn ps_mobile_max_profiles() -> u32 {
    MobileLimits::default().max_profiles
}

#[no_mangle]
pub extern "C" fn ps_mobile_max_storage_mb() -> u32 {
    MobileLimits::default().max_storage_mb_per_profile
}

#[no_mangle]
pub extern "C" fn ps_mobile_max_batch_files() -> u32 {
    MobileLimits::default().max_files_per_batch
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_abi_exports_match_mobile_limits() {
        assert_eq!(ps_mobile_schema_version(), 1);
        assert_eq!(ps_mobile_max_profiles(), 6);
        assert_eq!(ps_mobile_max_storage_mb(), 150);
        assert_eq!(ps_mobile_max_batch_files(), 20);
    }
}
