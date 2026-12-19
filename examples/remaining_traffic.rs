//! Show the remaining bytes in the open accounting window.

mod common;

fn remaining(total: i64, up: i64, down: i64) -> common::Result<Option<i64>> {
    if total < 0 || up < 0 || down < 0 {
        return Err("Invalid traffic counters".into());
    }
    if total == 0 {
        return Ok(None);
    }
    // Clamp overspend without overflowing the sum of the two counters.
    Ok(Some((total - up).saturating_sub(down).max(0)))
}

#[tokio::main]
async fn main() -> common::Result<()> {
    let email = common::required("XUI_CLIENT_EMAIL")?;
    let traffic = common::panel()?.clients().traffic(&email).await?;
    match remaining(traffic.total, traffic.up, traffic.down)? {
        None => println!("Unlimited"),
        Some(bytes) => println!("{bytes} bytes remaining"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::remaining;

    #[test]
    fn current_window_handles_unlimited_exhausted_and_invalid_counters() {
        assert_eq!(remaining(0, 10, 20).unwrap(), None);
        assert_eq!(remaining(100, 10, 20).unwrap(), Some(70));
        assert_eq!(remaining(100, 10, 90).unwrap(), Some(0));
        assert_eq!(remaining(100, 80, 90).unwrap(), Some(0));
        assert_eq!(remaining(1, i64::MAX, i64::MAX).unwrap(), Some(0));
        assert!(remaining(1, -1, 0).is_err());
        assert!(remaining(-1, 0, 0).is_err());
    }
}
