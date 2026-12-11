//! Unified single-binary integration test suite for `nsh-miuix`.
//! Consolidating all 8 suites into one integration target avoids 8x duplicate
//! GUI test binary linking while keeping every test module cleanly isolated.

use std::{
    ops::{Deref, DerefMut},
    sync::{RwLock, RwLockReadGuard, RwLockWriteGuard},
};

static GLOBAL_COUNTER_LOCK: RwLock<()> = RwLock::new(());

#[allow(dead_code)]
enum TestGuard {
    Read(RwLockReadGuard<'static, ()>),
    Write(RwLockWriteGuard<'static, ()>),
}

/// Wraps [`nsh_testing::Headless`] with a shared/exclusive lock guard (dropped
/// AFTER `Headless` shuts down) so all normal tests run concurrently while
/// process-global counter assertions (`bg_effect_frame_count`,
/// `scroll_end_haptic_count`) stay 100% deterministic under parallel `cargo test`.
pub(crate) struct TestApp {
    app: nsh_testing::Headless,
    _guard: TestGuard,
}

impl Deref for TestApp {
    type Target = nsh_testing::Headless;

    fn deref(&self) -> &Self::Target {
        &self.app
    }
}

impl DerefMut for TestApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.app
    }
}

pub(crate) fn start_headless(config: nsh_engine::EngineConfig) -> TestApp {
    let guard = GLOBAL_COUNTER_LOCK
        .read()
        .unwrap_or_else(|e| e.into_inner());
    let app = nsh_testing::Headless::start(config).unwrap();
    TestApp {
        app,
        _guard: TestGuard::Read(guard),
    }
}

pub(crate) fn start_exclusive_headless(config: nsh_engine::EngineConfig) -> TestApp {
    let guard = GLOBAL_COUNTER_LOCK
        .write()
        .unwrap_or_else(|e| e.into_inner());
    let app = nsh_testing::Headless::start(config).unwrap();
    TestApp {
        app,
        _guard: TestGuard::Write(guard),
    }
}

mod suite {
    mod controls;
    mod mobile_audit;
    mod motion;
    mod official_os4;
    mod overlays;
    mod phase4;
    mod preferences;
    mod tokens;
    mod v011_fixes;
}
