use std::time::{SystemTime, UNIX_EPOCH};

use super::{ClientConfig, ClientPatch};
use crate::{Error, Result};

const GIB: i64 = 1 << 30;
const DAY_MS: i64 = 86_400_000;

fn quota_bytes(gib: i64) -> Result<i64> {
    gib.checked_mul(GIB)
        .filter(|&bytes| bytes > 0)
        .ok_or_else(|| Error::Configuration("invalid or overflowing GiB quota".into()))
}

fn expiry_after(now: SystemTime, days: i64) -> Result<i64> {
    let elapsed = now
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Configuration("system clock precedes the Unix epoch".into()))?;
    let base = i64::try_from(elapsed.as_nanos().div_ceil(1_000_000))
        .map_err(|_| Error::Configuration("clock exceeds i64 milliseconds".into()))?;
    days.checked_mul(DAY_MS)
        .filter(|&delta| delta > 0)
        .and_then(|delta| base.checked_add(delta))
        .ok_or_else(|| Error::Configuration("invalid or overflowing expiry in days".into()))
}

impl ClientConfig {
    /// Sets a finite quota in whole `GiB` (1 `GiB` = 1,073,741,824 bytes).
    /// Set `total_gb` to zero directly for unlimited traffic.
    ///
    /// # Errors
    /// Rejects nonpositive quotas and byte counts exceeding `i64::MAX`.
    pub fn try_with_quota_gib(mut self, gib: i64) -> Result<Self> {
        self.total_gb = quota_bytes(gib)?;
        Ok(self)
    }

    /// Sets the Telegram user ID. Zero clears the association.
    #[must_use]
    pub const fn with_telegram_id(mut self, id: i64) -> Self {
        self.tg_id = id;
        self
    }

    /// Sets an absolute expiry from the local system clock at this call,
    /// rounded up to the next whole Unix millisecond, plus 24 hours per day.
    /// This replaces any previous expiry. Use [`crate::ClientsApi::bulk_adjust`]
    /// to extend a stored term. Set `expiry_time` to zero directly for no expiry.
    ///
    /// # Errors
    /// Rejects nonpositive days, a pre-epoch clock and timestamp overflow.
    pub fn try_with_expiry_days(mut self, days: i64) -> Result<Self> {
        self.expiry_time = expiry_after(SystemTime::now(), days)?;
        Ok(self)
    }
}

impl ClientPatch {
    /// Sets a finite quota in whole `GiB`. Use `total_gb: Some(0)` to remove it.
    ///
    /// # Errors
    /// Rejects nonpositive quotas and byte counts exceeding `i64::MAX`.
    pub fn try_with_quota_gib(mut self, gib: i64) -> Result<Self> {
        self.total_gb = Some(quota_bytes(gib)?);
        Ok(self)
    }

    /// Sets the Telegram user ID. Zero explicitly clears the association.
    #[must_use]
    pub const fn with_telegram_id(mut self, id: i64) -> Self {
        self.tg_id = Some(id);
        self
    }

    /// Replaces expiry with 24 hours per day from this call, using the same
    /// clock and precision as [`ClientConfig::try_with_expiry_days`].
    /// Use `expiry_time: Some(0)` to remove the expiry.
    ///
    /// # Errors
    /// Rejects nonpositive days, a pre-epoch clock and timestamp overflow.
    pub fn try_with_expiry_days(mut self, days: i64) -> Result<Self> {
        self.expiry_time = Some(expiry_after(SystemTime::now(), days)?);
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn relative_expiry_uses_whole_days_and_checked_unix_milliseconds() {
        let now = UNIX_EPOCH + Duration::from_millis(1_700_000_000_123);
        assert_eq!(expiry_after(now, 30).unwrap(), 1_702_592_000_123);
        let tick = Duration::from_micros(1);
        assert_eq!(expiry_after(now + tick, 1).unwrap(), 1_700_086_400_124);
        assert!(expiry_after(UNIX_EPOCH - tick, 1).is_err());
        let days = i64::MAX / DAY_MS;
        assert_eq!(expiry_after(UNIX_EPOCH, days).unwrap(), days * DAY_MS);
        assert!(expiry_after(now, days).is_err());
        assert!(expiry_after(UNIX_EPOCH, days + 1).is_err());
    }
}
