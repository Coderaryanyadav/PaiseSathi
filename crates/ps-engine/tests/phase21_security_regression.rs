//! Phase 21 defensive security regression test for SEC-21-01 (time-bound PIN rate limit).

use ps_engine::{EngineError, PaisaEngine};
use ps_security::SecurityError;
use tempfile::tempdir;

#[test]
fn sec_21_01_rate_limit_enforces_timed_backoff_without_permanent_lockout() {
    let dir = tempdir().unwrap();
    let mut engine = PaisaEngine::open_dir(dir.path()).unwrap();
    engine
        .initialize_first_run_with_kdf("482910", "Asha", "en", 8_192, 1, 1)
        .unwrap();
    engine.lock();

    // 4 consecutive wrong PIN attempts trigger a 5-second timed backoff.
    for _ in 0..4 {
        assert!(matches!(
            engine.unlock("000000"),
            Err(EngineError::Security(SecurityError::InvalidCredentials))
        ));
    }

    // Immediate 5th attempt (even with CORRECT PIN!) must return RateLimited.
    match engine.unlock("482910") {
        Err(EngineError::Security(SecurityError::RateLimited(secs))) => {
            assert!(secs > 0 && secs <= 5, "unexpected backoff: {secs}");
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
}
