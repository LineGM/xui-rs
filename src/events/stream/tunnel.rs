use std::{borrow::Cow, sync::Arc};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STANDARD};
use reqwest::StatusCode;
use rustls::{ClientConfig, pki_types::ServerName};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpStream, lookup_host},
};
use tokio_rustls::TlsConnector;
use tokio_socks::{TargetAddr, tcp::Socks5Stream};
use tokio_tungstenite::Connector;
use url::{Host, Url};

use super::{BoxedIo, insecure_rustls_connector, verified_tls_config};
use crate::{Client, Error, ProxyConfig, ProxyError, ProxyScheme, Result};

const MAX_CONNECT_RESPONSE_SIZE: usize = 16 * 1024;

pub(super) async fn open(proxy: &ProxyConfig, endpoint: &Url, client: &Client) -> Result<BoxedIo> {
    let result = match proxy.scheme() {
        ProxyScheme::Http | ProxyScheme::Https => open_http_tunnel(proxy, endpoint, client).await,
        ProxyScheme::Socks5 | ProxyScheme::Socks5h => open_socks_tunnel(proxy, endpoint).await,
    };
    result.map_err(|source| Error::Proxy {
        scheme: proxy.scheme(),
        url: Box::new(endpoint.clone()),
        source: Box::new(source),
    })
}

async fn open_http_tunnel(
    proxy: &ProxyConfig,
    endpoint: &Url,
    client: &Client,
) -> std::result::Result<BoxedIo, ProxyError> {
    let tcp = TcpStream::connect((proxy.host(), proxy.port()))
        .await
        .map_err(ProxyError::Io)?;
    let mut transport: BoxedIo = if proxy.scheme() == ProxyScheme::Https {
        let config = proxy_tls_config(client.accepts_invalid_certs())?;
        let server_name = ServerName::try_from(proxy.host().to_owned()).map_err(|_| {
            ProxyError::TlsConfiguration("proxy host is not a valid TLS server name".to_owned())
        })?;
        let tls = TlsConnector::from(config)
            .connect(server_name, tcp)
            .await
            .map_err(ProxyError::Io)?;
        Box::new(tls)
    } else {
        Box::new(tcp)
    };

    let authority = target_authority(endpoint)?;
    let authentication = proxy
        .credentials()
        .map_or_else(String::new, |(username, password)| {
            let encoded = BASE64_STANDARD.encode(format!("{username}:{password}"));
            format!("Proxy-Authorization: Basic {encoded}\r\n")
        });
    let request = format!(
        "CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\nUser-Agent: {}\r\n{authentication}\r\n",
        client.user_agent()
    );
    transport
        .write_all(request.as_bytes())
        .await
        .map_err(ProxyError::Io)?;
    transport.flush().await.map_err(ProxyError::Io)?;
    read_connect_response(&mut transport).await?;
    Ok(transport)
}

async fn read_connect_response(transport: &mut BoxedIo) -> std::result::Result<(), ProxyError> {
    let mut response = Vec::with_capacity(1024);
    while !response.windows(4).any(|window| window == b"\r\n\r\n") {
        if response.len() == MAX_CONNECT_RESPONSE_SIZE {
            return Err(ProxyError::HttpResponseTooLarge {
                limit: MAX_CONNECT_RESPONSE_SIZE,
            });
        }
        let remaining = MAX_CONNECT_RESPONSE_SIZE - response.len();
        let mut buffer = [0_u8; 1024];
        let capacity = remaining.min(buffer.len());
        let read = transport
            .read(&mut buffer[..capacity])
            .await
            .map_err(ProxyError::Io)?;
        if read == 0 {
            return Err(ProxyError::InvalidHttpResponse);
        }
        response.extend_from_slice(&buffer[..read]);
    }

    let mut headers = [httparse::EMPTY_HEADER; 32];
    let mut parsed = httparse::Response::new(&mut headers);
    match parsed.parse(&response) {
        Ok(httparse::Status::Complete(_)) => {}
        Ok(httparse::Status::Partial) | Err(_) => return Err(ProxyError::InvalidHttpResponse),
    }
    let status = parsed
        .code
        .and_then(|code| StatusCode::from_u16(code).ok())
        .ok_or(ProxyError::InvalidHttpResponse)?;
    if !status.is_success() {
        return Err(ProxyError::HttpStatus(status));
    }
    Ok(())
}

async fn open_socks_tunnel(
    proxy: &ProxyConfig,
    endpoint: &Url,
) -> std::result::Result<BoxedIo, ProxyError> {
    let host = endpoint.host_str().ok_or(ProxyError::InvalidHttpResponse)?;
    let port = endpoint
        .port_or_known_default()
        .ok_or(ProxyError::InvalidHttpResponse)?;
    if proxy.scheme().resolves_remotely() {
        let target = TargetAddr::Domain(Cow::Owned(host.to_owned()), port);
        return connect_socks(proxy, target)
            .await
            .map(|stream| Box::new(stream) as BoxedIo);
    }

    let addresses = lookup_host((host, port)).await.map_err(ProxyError::Io)?;
    let mut last_error = None;
    for address in addresses {
        match connect_socks(proxy, TargetAddr::Ip(address)).await {
            Ok(stream) => return Ok(Box::new(stream)),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| {
        ProxyError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "target hostname did not resolve",
        ))
    }))
}

async fn connect_socks(
    proxy: &ProxyConfig,
    target: TargetAddr<'_>,
) -> std::result::Result<Socks5Stream<TcpStream>, ProxyError> {
    let stream = match proxy.credentials() {
        Some((username, password)) => {
            Socks5Stream::connect_with_password(
                (proxy.host(), proxy.port()),
                target,
                username,
                password,
            )
            .await
        }
        None => Socks5Stream::connect((proxy.host(), proxy.port()), target).await,
    }
    .map_err(|source| ProxyError::Socks5(Box::new(source)))?;
    Ok(stream)
}

fn target_authority(endpoint: &Url) -> std::result::Result<String, ProxyError> {
    let host = endpoint.host().ok_or(ProxyError::InvalidHttpResponse)?;
    let port = endpoint
        .port_or_known_default()
        .ok_or(ProxyError::InvalidHttpResponse)?;
    Ok(match host {
        Host::Ipv6(address) => format!("[{address}]:{port}"),
        Host::Ipv4(address) => format!("{address}:{port}"),
        Host::Domain(domain) => format!("{domain}:{port}"),
    })
}

fn proxy_tls_config(
    accept_invalid_certs: bool,
) -> std::result::Result<Arc<ClientConfig>, ProxyError> {
    if accept_invalid_certs {
        return Ok(match insecure_rustls_connector() {
            Connector::Rustls(config) => config,
            _ => unreachable!("insecure connector is always rustls"),
        });
    }

    verified_tls_config(&[]).map_err(ProxyError::TlsConfiguration)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::duplex;

    async fn parse_connect_response(bytes: &[u8]) -> std::result::Result<(), ProxyError> {
        let (client, mut server) = duplex(MAX_CONNECT_RESPONSE_SIZE + 1024);
        let bytes = bytes.to_vec();
        let writer = tokio::spawn(async move {
            server.write_all(&bytes).await.unwrap();
            server.shutdown().await.unwrap();
        });
        let mut transport: BoxedIo = Box::new(client);
        let result = read_connect_response(&mut transport).await;
        writer.await.unwrap();
        result
    }

    #[tokio::test]
    async fn connect_response_parser_bounds_and_validates_proxy_headers() {
        parse_connect_response(b"HTTP/1.1 200 Connection established\r\nHeader: value\r\n\r\n")
            .await
            .unwrap();
        assert!(matches!(
            parse_connect_response(b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n").await,
            Err(ProxyError::HttpStatus(
                StatusCode::PROXY_AUTHENTICATION_REQUIRED
            ))
        ));
        assert!(matches!(
            parse_connect_response(b"not-http\r\n\r\n").await,
            Err(ProxyError::InvalidHttpResponse)
        ));
        assert!(matches!(
            parse_connect_response(b"HTTP/1.1 200").await,
            Err(ProxyError::InvalidHttpResponse)
        ));
        let oversized = vec![b'x'; MAX_CONNECT_RESPONSE_SIZE];
        assert!(matches!(
            parse_connect_response(&oversized).await,
            Err(ProxyError::HttpResponseTooLarge { limit }) if limit == MAX_CONNECT_RESPONSE_SIZE
        ));
    }

    #[test]
    fn proxy_tls_supports_verified_and_explicitly_insecure_connectors() {
        assert!(proxy_tls_config(true).is_ok());
        assert!(proxy_tls_config(false).is_ok());
    }

    #[test]
    fn connect_uses_a_port_and_brackets_ipv6() {
        let domain = Url::parse("wss://panel.example.com/ws").unwrap();
        let ipv4 = Url::parse("ws://127.0.0.1:8080/ws").unwrap();
        let ipv6 = Url::parse("ws://[::1]:8080/ws").unwrap();
        assert_eq!(target_authority(&domain).unwrap(), "panel.example.com:443");
        assert_eq!(target_authority(&ipv4).unwrap(), "127.0.0.1:8080");
        assert_eq!(target_authority(&ipv6).unwrap(), "[::1]:8080");
    }
}
