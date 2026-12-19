#![allow(missing_docs)]

mod common;

use std::env::{self, VarError};

use xui_rs::{Client, ProxyConfig};

fn proxy_password(value: Result<String, VarError>) -> common::Result<String> {
    // An explicitly empty password is valid. Preserve whitespace as supplied.
    value.map_err(|_| "XUI_PROXY_PASSWORD must be set and valid UTF-8".into())
}

fn main() -> common::Result<()> {
    let panel_url = common::panel_url()?;
    let mut proxy = ProxyConfig::new(common::required("XUI_PROXY_URL")?)?;
    if env::var_os("XUI_PROXY_USERNAME").is_some() {
        let username = common::required("XUI_PROXY_USERNAME")?;
        let password = proxy_password(env::var("XUI_PROXY_PASSWORD"))?;
        proxy = proxy.with_basic_auth(username, password)?;
    }

    let _client = Client::builder(panel_url)?.proxy(proxy).build()?;
    println!("Configured proxied client");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proxy_password_distinguishes_empty_missing_and_invalid_values() {
        for value in ["", "  ", " password "] {
            assert_eq!(proxy_password(Ok(value.into())).unwrap(), value);
        }
        assert!(proxy_password(Err(VarError::NotPresent)).is_err());
        let error = proxy_password(Err(VarError::NotUnicode("private".into()))).unwrap_err();
        assert!(!format!("{error:?}").contains("private"));
    }
}
