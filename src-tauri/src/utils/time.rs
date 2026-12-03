use time::OffsetDateTime;

/// Return the current Unix timestamp in milliseconds.
pub fn now_timestamp_millis() -> i64 {
  (OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

/// Convert Unix milliseconds to UTC, returning None for out-of-range timestamps.
pub fn from_timestamp_millis(timestamp: i64) -> Option<OffsetDateTime> {
  OffsetDateTime::from_unix_timestamp_nanos(i128::from(timestamp) * 1_000_000).ok()
}
