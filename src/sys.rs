// Copyright 2026 The android-chrono-tz Authors.
// This project is dual-licensed under Apache 2.0 and MIT terms.
// See LICENSE-APACHE and LICENSE-MIT for details.

//! Declarations for functions from Bionic.

use libc::{c_char, c_int, time_t, tm};

/// Opaque type returned by `tzalloc`.
pub enum Timezone {}

/// Opaque pointer type returned by `tzalloc`.
#[allow(non_camel_case_types)]
pub type timezone_t = *mut Timezone;

// Timezone access functions added in API level 35. These are prefereable to `localtime_r` /
// `mktime` if they are available, as they don't access environment variables and so avoid any
// potential thread-safety issues with them.
unsafe extern "C" {
    pub unsafe fn localtime_rz(tz: timezone_t, t: *const time_t, tm: *mut tm) -> *mut tm;
    pub unsafe fn mktime_z(tz: timezone_t, tm: *mut tm) -> time_t;
    pub unsafe fn tzalloc(id: *const c_char) -> timezone_t;
    pub unsafe fn tzfree(tz: timezone_t);
}

pub const DST_IN_EFFECT: c_int = 1;
pub const DST_NOT_IN_EFFECT: c_int = 0;
pub const DST_UNKNOWN: c_int = -1;
