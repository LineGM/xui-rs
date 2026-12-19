#![allow(missing_docs)]

mod common;

use xui_rs::{Client, LoginRequest};

#[tokio::main]
async fn main() -> common::Result<()> {
    let panel_url = common::panel_url()?;
    let username = common::required("XUI_USERNAME")?;
    let password = common::required("XUI_PASSWORD")?;

    let client = Client::new(panel_url)?;
    client
        .auth()
        .login(LoginRequest::new(username, password))
        .await?;
    println!("Authenticated successfully");
    client.auth().logout().await?;
    Ok(())
}
