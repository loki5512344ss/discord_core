use crate::HttpError;
use std::time::Duration;

pub(crate) fn delay(seconds: f64) -> Result<Duration, HttpError> {
    let duration = Duration::try_from_secs_f64(seconds).map_err(|_| HttpError::InvalidRateLimit)?;
    // Reject corrupt/unbounded deadlines rather than panicking in Instant arithmetic.
    if duration > Duration::from_secs(86400) {
        return Err(HttpError::InvalidRateLimit);
    }
    Ok(duration.max(Duration::from_millis(1)))
}
