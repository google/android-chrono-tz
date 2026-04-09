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

use crate::inner::TzInner;
pub use crate::local::Local;
use chrono::{FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone};
use libc::time_t;
use std::{
    ffi::NulError,
    fmt::{self, Debug, Display, Formatter},
    io,
    sync::Arc,
};
use thiserror::Error;

/// An error getting a timezone from the system database.
#[derive(Debug, Error)]
pub enum TzError {
    #[error("Invalid string for timezone ID: {0}")]
    InvalidId(#[from] NulError),
    #[error("Error allocating timezone: {0}")]
    Io(#[from] io::Error),
}

/// An offset for a timezone from the system database.
#[derive(Clone, Debug)]
pub struct TzOffset {
    timezone: Arc<TzInner>,
    time: time_t,
}

impl TzOffset {
    /// Returns the name of the timezone offset.
    pub fn name(&self) -> &str {
        self.timezone.name_at_utc_timestamp(self.time)
    }
}

impl Display for TzOffset {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl Offset for TzOffset {
    fn fix(&self) -> FixedOffset {
        self.timezone.offset_at_utc_timestamp(self.time)
    }
}

/// A named timezone.
#[derive(Clone, Debug)]
pub struct Tz {
    timezone: Arc<TzInner>,
}

impl Tz {
    /// Returns a new `Tz` for the timezone with the given Olson ID.
    pub fn new(olson_id: &str) -> Result<Self, TzError> {
        Ok(Self {
            timezone: Arc::new(TzInner::new(olson_id)?),
        })
    }

    /// Returns a new `Tz` for the current local system timezone as seen in Settings, from the
    /// `persist.sys.timezone` property.
    ///
    /// Note that this ignores the `TZ` environment variable.
    pub fn local() -> Result<Self, TzError> {
        Ok(Self {
            timezone: Arc::new(TzInner::local()?),
        })
    }
}

impl TimeZone for Tz {
    type Offset = TzOffset;

    fn from_offset(offset: &TzOffset) -> Self {
        Self {
            timezone: offset.timezone.clone(),
        }
    }

    fn offset_from_local_date(&self, local: &NaiveDate) -> MappedLocalTime<TzOffset> {
        self.offset_from_local_datetime(&local.and_time(NaiveTime::MIN))
    }

    fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<TzOffset> {
        self.timezone
            .timestamp_from_local_datetime(local)
            .map(|time| TzOffset {
                timezone: self.timezone.clone(),
                time,
            })
    }

    fn offset_from_utc_date(&self, utc: &NaiveDate) -> TzOffset {
        self.offset_from_utc_datetime(&utc.and_time(NaiveTime::MIN))
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> TzOffset {
        TzOffset {
            timezone: self.timezone.clone(),
            time: utc.and_utc().timestamp() as time_t,
        }
    }
}
