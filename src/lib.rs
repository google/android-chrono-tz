// Copyright 2026 The android-chrono-tz Authors.
// This project is dual-licensed under Apache 2.0 and MIT terms.
// See LICENSE-APACHE and LICENSE-MIT for details.

//! This crates provides a chrono `TimeZone` implementation to correctly fetch the local timezone on
//! Android, using the `localtime_rz` and `mktime_z` functions from Bionic.
//!
//! Unlike `localtime` and `mktime` these functions are fully thread-safe. They were added in
//! Android 15 (API level 35) so won't work in earlier Android versions. If you're using this crate
//! in an Android app then ensure your `minSdk` is set to 35 or higher.

mod sys;

use crate::sys::{localtime_rz, mktime_z, tzalloc, tzfree};
use chrono::{
    DateTime, Datelike, FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime, NaiveTime,
    TimeZone, Timelike, Utc,
};
use libc::time_t;
use std::{io, mem, ptr::null};

/// The local system timezone as seen in Settings, from the `persist.sys.timezone` property.
///
/// Note that this ignores the `TZ` environment variable.
#[derive(Copy, Clone, Debug)]
pub struct Local;

impl Local {
    /// Returns a `DateTime<Local>` for the current date, time and timezone offset.
    pub fn now() -> DateTime<Self> {
        Utc::now().with_timezone(&Self)
    }
}

impl TimeZone for Local {
    type Offset = FixedOffset;

    fn from_offset(_offset: &Self::Offset) -> Self {
        Self
    }

    fn offset_from_local_date(&self, local: &NaiveDate) -> MappedLocalTime<Self::Offset> {
        self.offset_from_local_datetime(&local.and_time(NaiveTime::MIN))
    }

    fn offset_from_local_datetime(&self, local: &NaiveDateTime) -> MappedLocalTime<Self::Offset> {
        // Calling mktime with different isdst values allows us to detect the ambiguous case where DST
        // ends.
        let (utc_timestamp, _isdst) = mktime_with_dst(local, -1);
        let (utc_timestamp0, isdst0) = mktime_with_dst(local, 0);
        let (utc_timestamp1, isdst1) = mktime_with_dst(local, 1);
        if utc_timestamp == -1 {
            MappedLocalTime::None
        } else if isdst0 == isdst1 {
            MappedLocalTime::Single(offset_from_timestamp(local, utc_timestamp))
        } else {
            MappedLocalTime::Ambiguous(
                offset_from_timestamp(local, utc_timestamp0),
                offset_from_timestamp(local, utc_timestamp1),
            )
        }
    }

    fn offset_from_utc_date(&self, utc: &NaiveDate) -> Self::Offset {
        self.offset_from_utc_datetime(&utc.and_time(NaiveTime::MIN))
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> Self::Offset {
        let time = utc.and_utc().timestamp() as time_t;
        // SAFETY: An all-zero `struct tm` is valid.
        let mut result = unsafe { mem::zeroed() };

        // SAFETY: tzalloc accepts a null pointer to use the current system timezone.
        let timezone = unsafe { tzalloc(null()) };
        if timezone.is_null() {
            panic!("tzalloc failed: {}", io::Error::last_os_error());
        }
        // SAFETY: `timezone` was just returned by `tzalloc`, and the other pointers are valid for
        // the duration of the call because they come from references.
        unsafe {
            if localtime_rz(timezone, &time, &mut result).is_null() {
                panic!("localtime_rz failed: {}", io::Error::last_os_error());
            }
        }
        // SAFETY: tzfree is only called after the timezone is no longer used.
        unsafe {
            tzfree(timezone);
        }

        FixedOffset::east_opt(
            result
                .tm_gmtoff
                .try_into()
                .expect("localtime_r returned invalid UTC offset"),
        )
        .expect("localtime_r returned invalid UTC offset")
    }
}

fn offset_from_timestamp(local: &NaiveDateTime, utc_timestamp: time_t) -> FixedOffset {
    FixedOffset::east_opt(
        (local.and_utc().timestamp() - utc_timestamp)
            .try_into()
            .expect("Invalid UTC offset"),
    )
    .expect("Invalid UTC offset")
}

/// Calls `mktime_z` from libc with the given local date-time and isdst value.
///
/// Returns the timestamp and new isdst value set by `mktime_z`.
fn mktime_with_dst(local: &NaiveDateTime, isdst: i32) -> (time_t, i32) {
    let mut tm = libc::tm {
        tm_sec: local.second() as i32,
        tm_min: local.minute() as i32,
        tm_hour: local.hour() as i32,
        tm_mday: local.day() as i32,
        tm_mon: local.month0() as i32,
        tm_year: local.year() - 1900,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: isdst,
        tm_gmtoff: 0,
        tm_zone: null(),
    };

    // SAFETY: tzalloc accepts a null pointer to use the current system timezone.
    let timezone = unsafe { tzalloc(null()) };
    if timezone.is_null() {
        panic!("tzalloc failed: {}", io::Error::last_os_error());
    }

    // SAFETY: mktime_z only accesses the struct tm it is passed during the call, and doesn't store
    // the pointer to access later. The tm_zone it sets in tm may only be valid as long as the
    // timezone is, but that's fine as we don't access tm_zone.
    let timestamp = unsafe { mktime_z(timezone, &mut tm) };

    // SAFETY: tzfree is only called after the timezone is no longer used.
    unsafe {
        tzfree(timezone);
    }

    (timestamp, tm.tm_isdst)
}
