// Copyright 2026 The android-chrono-tz Authors.
// This project is dual-licensed under Apache 2.0 and MIT terms.
// See LICENSE-APACHE and LICENSE-MIT for details.

//! `Local` timezone type.

use crate::inner::TzInner;
use chrono::{
    DateTime, FixedOffset, MappedLocalTime, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc,
};
use libc::time_t;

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
        TzInner::local()
            .unwrap()
            .timestamp_from_local_datetime(local)
            .map(|time| offset_from_timestamp(local, time))
    }

    fn offset_from_utc_date(&self, utc: &NaiveDate) -> Self::Offset {
        self.offset_from_utc_datetime(&utc.and_time(NaiveTime::MIN))
    }

    fn offset_from_utc_datetime(&self, utc: &NaiveDateTime) -> Self::Offset {
        let time = utc.and_utc().timestamp() as time_t;
        TzInner::local().unwrap().offset_at_utc_timestamp(time)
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
