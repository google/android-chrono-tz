// Copyright 2026 The android-chrono-tz Authors.
// This project is dual-licensed under Apache 2.0 and MIT terms.
// See LICENSE-APACHE and LICENSE-MIT for details.

use crate::{
    TzError,
    sys::{
        DST_IN_EFFECT, DST_NOT_IN_EFFECT, DST_UNKNOWN, localtime_rz, mktime_z, timezone_t, tzalloc,
        tzfree,
    },
};
use chrono::{Datelike, FixedOffset, MappedLocalTime, NaiveDateTime, Timelike};
use libc::time_t;
use std::{ffi::CString, io, ptr::null};

#[derive(Debug)]
pub struct TzInner {
    timezone: timezone_t,
}

impl TzInner {
    /// Returns a new `TzInner` for the timezone with the given Olson ID.
    pub fn new(olson_id: &str) -> Result<Self, TzError> {
        let id = CString::new(olson_id)?;
        // SAFETY: The id is a valid C string because it comes from a CString.
        let timezone = unsafe { tzalloc(id.as_ptr()) };
        if timezone.is_null() {
            Err(TzError::Io(io::Error::last_os_error()))
        } else {
            Ok(Self { timezone })
        }
    }

    /// Returns a new `TzInner` for the current local system timezone as seen in Settings, from the
    /// `persist.sys.timezone` property.
    ///
    /// Note that this ignores the `TZ` environment variable.
    pub fn local() -> Result<Self, TzError> {
        // SAFETY: tzalloc accepts a null pointer to use the current system timezone.
        let timezone = unsafe { tzalloc(null()) };
        if timezone.is_null() {
            Err(TzError::Io(io::Error::last_os_error()))
        } else {
            Ok(Self { timezone })
        }
    }

    pub fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> FixedOffset {
        let time = utc.and_utc().timestamp() as time_t;
        let mut result = libc::tm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
            tm_gmtoff: 0,
            tm_zone: null(),
        };

        // SAFETY: `timezone` was returned by `tzalloc`, and the other pointers are valid for the
        // duration of the call because they come from references.
        unsafe {
            if localtime_rz(self.timezone, &time, &mut result).is_null() {
                panic!("localtime_rz failed: {}", io::Error::last_os_error());
            }
        }

        FixedOffset::east_opt(
            result
                .tm_gmtoff
                .try_into()
                .expect("localtime_r returned invalid UTC offset"),
        )
        .expect("localtime_r returned invalid UTC offset")
    }

    pub fn offset_from_local_datetime(
        &self,
        local: &NaiveDateTime,
    ) -> MappedLocalTime<FixedOffset> {
        // Calling mktime with different isdst values allows us to detect the ambiguous case where DST
        // ends.
        let (utc_timestamp, _isdst) = self.mktime_with_dst(local, DST_UNKNOWN);
        let (utc_timestamp_without_dst, isdst0) = self.mktime_with_dst(local, DST_NOT_IN_EFFECT);
        let (utc_timestamp_with_dst, isdst1) = self.mktime_with_dst(local, DST_IN_EFFECT);
        if utc_timestamp == -1 {
            MappedLocalTime::None
        } else if isdst0 == isdst1 {
            MappedLocalTime::Single(offset_from_timestamp(local, utc_timestamp))
        } else {
            MappedLocalTime::Ambiguous(
                offset_from_timestamp(local, utc_timestamp_without_dst),
                offset_from_timestamp(local, utc_timestamp_with_dst),
            )
        }
    }

    /// Calls `mktime_z` from libc with the given local date-time and isdst value.
    ///
    /// Returns the timestamp and new isdst value set by `mktime_z`.
    fn mktime_with_dst(&self, local: &NaiveDateTime, isdst: i32) -> (time_t, i32) {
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

        // SAFETY: mktime_z only accesses the struct tm it is passed during the call, and doesn't store
        // the pointer to access later. The tm_zone it sets in tm may only be valid as long as the
        // timezone is, but that's fine as we don't access tm_zone.
        let timestamp = unsafe { mktime_z(self.timezone, &mut tm) };

        (timestamp, tm.tm_isdst)
    }
}

impl Drop for TzInner {
    fn drop(&mut self) {
        // SAFETY: The timezone must be valid because it was allocated with `tzalloc`, and won't be
        // used anymore as this `Tz` is being dropped.
        unsafe { tzfree(self.timezone) }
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
