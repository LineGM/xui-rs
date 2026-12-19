//! Reads server status with a Monitor or Admin token.

mod common;

#[tokio::main]
async fn main() -> common::Result<()> {
    let status = common::panel()?.server().status().await?;
    println!("Panel reachable. CPU {:.1}%", status.cpu);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::env::VarError;

    use super::common;

    #[test]
    fn only_a_missing_primary_url_allows_fallback() {
        let legacy = || Ok("legacy".to_owned());
        let primary = common::resolve_url(Ok("primary".into()), legacy).unwrap();
        assert_eq!(primary, "primary");
        let url = common::resolve_url(Err(VarError::NotPresent), legacy).unwrap();
        assert_eq!(url, "legacy");
        for value in ["", "  "] {
            assert!(common::resolve_url(Ok(value.into()), legacy).is_err());
        }
        let missing = common::resolve_url(Err(VarError::NotPresent), || Err("unset".into()));
        assert!(format!("{:?}", missing.unwrap_err()).contains("XUI_URL"));
    }

    #[test]
    fn failure_diagnostics_do_not_include_request_context() {
        let error = xui_rs::Error::Configuration("private".into());
        let message = format!("{:?}", common::ExampleError::from(error));
        assert!(message.contains("configuration"));
        assert!(!message.contains("private"));
    }
}
