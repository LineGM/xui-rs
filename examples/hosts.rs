//! Lists host overrides and builds a typed create request.

mod common;

use xui_rs::{HostGroup, HostSecurity};

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = common::panel()?;

    let existing = client.hosts().list().await?;
    println!("{} host override groups", existing.len());

    let mut proposed = HostGroup::new(vec![7], "production CDN");
    proposed.hosts = vec!["cdn.example.com".into()];
    proposed.options.port = 443;
    proposed.options.security = HostSecurity::Tls;
    proposed.options.sni = "origin.example.com".into();

    // Creation is explicit because it expands into persistent database rows.
    // let created = client.hosts().create(&proposed).await?;
    println!("Prepared {} host overrides", proposed.hosts.len());
    Ok(())
}
