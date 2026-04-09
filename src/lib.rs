// Copyright 2026 The android-chrono-tz Authors.
// This project is dual-licensed under Apache 2.0 and MIT terms.
// See LICENSE-APACHE and LICENSE-MIT for details.

//! This crates provides a chrono `TimeZone` implementation to correctly fetch the local timezone on
//! Android, using the `localtime_rz` and `mktime_z` functions from Bionic.
//!
//! Unlike `localtime` and `mktime` these functions are fully thread-safe. They were added in
//! Android 15 (API level 35) so won't work in earlier Android versions. If you're using this crate
//! in an Android app then ensure your `minSdk` is set to 35 or higher.

mod inner;
mod local;
mod sys;

pub use crate::local::Local;
use std::{ffi::NulError, io};
use thiserror::Error;

/// An error getting a timezone from the system database.
#[derive(Debug, Error)]
pub enum TzError {
    #[error("Invalid string for timezone ID: {0}")]
    InvalidId(#[from] NulError),
    #[error("Error allocating timezone: {0}")]
    Io(#[from] io::Error),
}
