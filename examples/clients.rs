#![allow(missing_docs)]

mod common;

use xui_rs::{ClientPageRequest, ClientSort, ClientStatusFilter, SortOrder};

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = common::panel()?;

    let page = client
        .clients()
        .list_paged(&ClientPageRequest {
            statuses: vec![ClientStatusFilter::Online],
            sort: Some(ClientSort::LastOnline),
            order: SortOrder::Descending,
            ..ClientPageRequest::default()
        })
        .await?;

    println!(
        "showing {} of {} clients; {} currently online",
        page.items.len(),
        page.filtered,
        page.summary.online_count
    );
    if std::env::var_os("XUI_CLIENT_EMAIL").is_some() {
        let email = common::required("XUI_CLIENT_EMAIL")?;
        let usage = client.clients().usage_history(&email).await?;
        println!("{} closed accounting windows", usage.windows.len());
    }

    Ok(())
}
