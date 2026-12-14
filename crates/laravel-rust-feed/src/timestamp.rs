use crate::FeedError;

const SECONDS_PER_DAY: i64 = 86_400;
const FIRST_YEAR: i32 = 1970;
const LAST_YEAR: i32 = 9999;
const MAX_UNIX_SECS: i64 = days_from_epoch(LAST_YEAR + 1) * SECONDS_PER_DAY - 1;
const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAY_NAMES: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];

/// A validated Gregorian UTC date and time with second precision, in years 1970–9999.
///
/// ```
/// use laravel_rust_feed::FeedTimestamp;
///
/// let timestamp = FeedTimestamp::from_ymd_hms(2026, 12, 14, 12, 0, 0)?;
/// assert_eq!(timestamp.to_rfc3339(), "2026-12-14T12:00:00Z");
/// # Ok::<(), laravel_rust_feed::FeedError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeedTimestamp(i64);

impl FeedTimestamp {
    /// Validate seconds since the Unix epoch, from 0 to 253402300799 inclusive.
    ///
    /// ```
    /// use laravel_rust_feed::FeedTimestamp;
    ///
    /// assert_eq!(FeedTimestamp::from_unix_secs(0)?.to_rfc3339(), "1970-01-01T00:00:00Z");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn from_unix_secs(seconds: i64) -> Result<Self, FeedError> {
        if (0..=MAX_UNIX_SECS).contains(&seconds) {
            Ok(Self(seconds))
        } else {
            Err(FeedError::InvalidTimestamp)
        }
    }

    /// Validate a Gregorian date and UTC time. Seconds range from 0 through 59.
    ///
    /// ```
    /// use laravel_rust_feed::FeedTimestamp;
    ///
    /// assert!(FeedTimestamp::from_ymd_hms(2000, 2, 29, 12, 0, 0).is_ok());
    /// assert!(FeedTimestamp::from_ymd_hms(2100, 2, 29, 12, 0, 0).is_err());
    /// ```
    pub fn from_ymd_hms(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, FeedError> {
        if !(FIRST_YEAR..=LAST_YEAR).contains(&year)
            || !(1..=12).contains(&month)
            || !(1..=month_length(year, month)).contains(&day)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return Err(FeedError::InvalidTimestamp);
        }

        let preceding_months: i64 = (1..month).map(|month| i64::from(month_length(year, month))).sum();
        let days = days_from_epoch(year) + preceding_months + i64::from(day - 1);
        Ok(Self(
            days * SECONDS_PER_DAY + i64::from(hour) * 3600 + i64::from(minute) * 60 + i64::from(second),
        ))
    }

    /// Format an RSS date with the day of the week and a numeric UTC offset.
    ///
    /// ```
    /// use laravel_rust_feed::FeedTimestamp;
    ///
    /// assert_eq!(FeedTimestamp::from_unix_secs(0)?.to_rfc2822(), "Thu, 01 Jan 1970 00:00:00 +0000");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn to_rfc2822(&self) -> String {
        let (year, month, day, hour, minute, second) = self.parts();
        let weekday = WEEKDAY_NAMES[(self.0 / SECONDS_PER_DAY % 7) as usize];
        let month = MONTH_NAMES[usize::from(month - 1)];
        format!("{weekday}, {day:02} {month} {year:04} {hour:02}:{minute:02}:{second:02} +0000")
    }

    /// Format an Atom or JSON Feed date as RFC 3339 in UTC.
    ///
    /// ```
    /// use laravel_rust_feed::FeedTimestamp;
    ///
    /// assert_eq!(FeedTimestamp::from_unix_secs(1)?.to_rfc3339(), "1970-01-01T00:00:01Z");
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub fn to_rfc3339(&self) -> String {
        let (year, month, day, hour, minute, second) = self.parts();
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
    }

    /// Return the number of seconds since 1970-01-01 at 00:00:00 UTC.
    ///
    /// ```
    /// use laravel_rust_feed::FeedTimestamp;
    ///
    /// assert_eq!(FeedTimestamp::from_ymd_hms(1970, 1, 2, 0, 0, 0)?.unix_secs(), 86_400);
    /// # Ok::<(), laravel_rust_feed::FeedError>(())
    /// ```
    pub const fn unix_secs(&self) -> i64 {
        self.0
    }

    fn parts(self) -> (i32, u8, u8, i64, i64, i64) {
        let days = self.0 / SECONDS_PER_DAY;
        let time = self.0 % SECONDS_PER_DAY;

        // A 366-day year gives a lower bound. Advance until the next year starts after this date.
        let mut year = FIRST_YEAR + (days / 366) as i32;
        while days_from_epoch(year + 1) <= days {
            year += 1;
        }

        let mut day = days - days_from_epoch(year);
        let mut month = 1;
        while day >= i64::from(month_length(year, month)) {
            day -= i64::from(month_length(year, month));
            month += 1;
        }

        (year, month, day as u8 + 1, time / 3600, time / 60 % 60, time % 60)
    }
}

fn month_length(year: i32, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

const fn days_from_epoch(year: i32) -> i64 {
    days_before_year(year as i64) - days_before_year(FIRST_YEAR as i64)
}

const fn days_before_year(year: i64) -> i64 {
    let previous = year - 1;
    365 * previous + previous / 4 - previous / 100 + previous / 400
}
