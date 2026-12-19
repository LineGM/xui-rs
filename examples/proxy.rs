#![allow(missing_docs)]

mod common;

use xui_rs::{Client, ProxyConfig};

fn main() -> common::Result<()> {
    let panel_url = common::panel_url()?;
    let mut proxy = ProxyConfig::new(common::required("XUI_PROXY_URL")?)?;
    if std::env::var_os("XUI_PROXY_USERNAME").is_some() {
        let username = common::required("XUI_PROXY_USERNAME")?;
        let password = common::required("XUI_PROXY_PASSWORD")?;
        proxy = proxy.with_basic_auth(username, password)?;
    }

    let _client = Client::builder(panel_url)?.proxy(proxy).build()?;
    println!("Configured proxied client");
    Ok(())
}
