use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

static DESKTOP: RwLock<()> = RwLock::new(());

pub(super) fn shared_desktop() -> RwLockReadGuard<'static, ()> {
    super::test_build::mac_app();
    DESKTOP.read().unwrap_or_else(|error| error.into_inner())
}

pub(super) fn exclusive_desktop() -> RwLockWriteGuard<'static, ()> {
    super::test_build::mac_app();
    DESKTOP.write().unwrap_or_else(|error| error.into_inner())
}
