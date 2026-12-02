// SPDX-License-Identifier: GPL-3.0-or-later

//! Proxy servers: types, input checks, and the requests that manage them.
//!
//! Passwords and secrets must not reach a log. `Debug` hides them.

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::log::Redacted;

/// Shortest `MTProto` secret: 16 bytes as hexadecimal text.
const MIN_HEX_SECRET_LENGTH: usize = 32;

/// Shortest `MTProto` secret: 16 bytes as base64 text without padding.
const MIN_BASE64_SECRET_LENGTH: usize = 22;

/// Protocol of a proxy server and its login data.
#[derive(Clone, Eq, PartialEq)]
pub enum ProxyKind {
    /// A SOCKS5 proxy. Username and password can be empty.
    Socks5 {
        /// Login name.
        username: String,
        /// Login password.
        password: String,
    },
    /// An HTTP proxy. Username and password can be empty.
    Http {
        /// Login name.
        username: String,
        /// Login password.
        password: String,
        /// The proxy cannot open TCP connections with `HTTP CONNECT`.
        http_only: bool,
    },
    /// A Telegram `MTProto` proxy.
    Mtproto {
        /// Secret of the proxy, hexadecimal or base64.
        secret: String,
    },
}

impl std::fmt::Debug for ProxyKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Socks5 { .. } => "Socks5",
            Self::Http { .. } => "Http",
            Self::Mtproto { .. } => "Mtproto",
        };
        write!(formatter, "{name}({:?})", Redacted(()))
    }
}

/// Address and protocol of a proxy server.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Proxy {
    /// Domain or IP address.
    pub server: String,
    /// Port, 1 to 65535.
    pub port: u16,
    /// Protocol and login data.
    pub kind: ProxyKind,
}

/// The part of a [`Proxy`] that is not valid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InvalidProxyField {
    /// The server is empty.
    Server,
    /// The port is 0.
    Port,
    /// The `MTProto` secret is not hexadecimal or base64.
    Secret,
}

impl Proxy {
    /// Checks the input of the user before it goes to `TDLib`.
    ///
    /// # Errors
    ///
    /// Returns the first field that is not valid.
    pub fn validate(&self) -> Result<(), InvalidProxyField> {
        if self.server.trim().is_empty() {
            return Err(InvalidProxyField::Server);
        }
        if self.port == 0 {
            return Err(InvalidProxyField::Port);
        }
        match &self.kind {
            ProxyKind::Mtproto { secret } if !is_valid_secret(secret) => {
                Err(InvalidProxyField::Secret)
            }
            _ => Ok(()),
        }
    }
}

/// Tells if the text has the form of an `MTProto` secret. `TDLib` checks the content.
#[must_use]
pub fn is_valid_secret(secret: &str) -> bool {
    is_hex_secret(secret) || is_base64_secret(secret)
}

fn is_hex_secret(secret: &str) -> bool {
    secret.len() >= MIN_HEX_SECRET_LENGTH
        && secret.len().is_multiple_of(2)
        && secret.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Accepts the standard and the URL alphabet, with or without padding.
fn is_base64_secret(secret: &str) -> bool {
    let data = secret
        .strip_suffix("==")
        .or_else(|| secret.strip_suffix('='))
        .unwrap_or(secret);
    data.len() >= MIN_BASE64_SECRET_LENGTH
        && data.len() % 4 != 1
        && data
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+/-_".contains(&byte))
}

/// A proxy that `TDLib` has in its list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddedProxy {
    /// Identifier for the requests.
    pub id: i32,
    /// `TDLib` connects through this proxy. Only one proxy is enabled at a time.
    pub is_enabled: bool,
    /// Address and protocol.
    pub proxy: Proxy,
}

impl From<types::AddedProxy> for AddedProxy {
    fn from(added: types::AddedProxy) -> Self {
        Self {
            id: added.id,
            is_enabled: added.is_enabled,
            proxy: added.proxy.into(),
        }
    }
}

impl From<types::Proxy> for Proxy {
    fn from(proxy: types::Proxy) -> Self {
        let kind = match proxy.r#type {
            enums::ProxyType::Socks5(data) => ProxyKind::Socks5 {
                username: data.username,
                password: data.password,
            },
            enums::ProxyType::Http(data) => ProxyKind::Http {
                username: data.username,
                password: data.password,
                http_only: data.http_only,
            },
            enums::ProxyType::Mtproto(data) => ProxyKind::Mtproto {
                secret: data.secret,
            },
        };
        Self {
            server: proxy.server,
            // `TDLib` accepts only valid ports, so 0 does not occur.
            port: u16::try_from(proxy.port).unwrap_or_default(),
            kind,
        }
    }
}

impl From<Proxy> for types::Proxy {
    fn from(proxy: Proxy) -> Self {
        let r#type = match proxy.kind {
            ProxyKind::Socks5 { username, password } => {
                enums::ProxyType::Socks5(types::ProxyTypeSocks5 { username, password })
            }
            ProxyKind::Http {
                username,
                password,
                http_only,
            } => enums::ProxyType::Http(types::ProxyTypeHttp {
                username,
                password,
                http_only,
            }),
            ProxyKind::Mtproto { secret } => {
                enums::ProxyType::Mtproto(types::ProxyTypeMtproto { secret })
            }
        };
        Self {
            server: proxy.server,
            port: i32::from(proxy.port),
            r#type,
        }
    }
}

impl Client {
    /// Returns the proxies that `TDLib` has.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn get_proxies(&self) -> Result<Vec<AddedProxy>> {
        let enums::AddedProxies::AddedProxies(list) = functions::get_proxies(self.id()).await?;
        Ok(list.proxies.into_iter().map(AddedProxy::from).collect())
    }

    /// Adds a proxy. `enable` also makes `TDLib` connect through it.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the proxy.
    pub async fn add_proxy(&self, proxy: Proxy, enable: bool) -> Result<()> {
        functions::add_proxy(proxy.into(), enable, self.id()).await?;
        Ok(())
    }

    /// Replaces the data of a proxy.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the proxy or does not have the ID.
    pub async fn edit_proxy(&self, id: i32, proxy: Proxy, enable: bool) -> Result<()> {
        functions::edit_proxy(id, proxy.into(), enable, self.id()).await?;
        Ok(())
    }

    /// Connects through this proxy. The other proxies are then disabled.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` does not have the ID.
    pub async fn enable_proxy(&self, id: i32) -> Result<()> {
        functions::enable_proxy(id, self.id())
            .await
            .map_err(Error::from)
    }

    /// Connects without a proxy.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn disable_proxy(&self) -> Result<()> {
        functions::disable_proxy(self.id())
            .await
            .map_err(Error::from)
    }

    /// Deletes a proxy from the list.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` does not have the ID.
    pub async fn remove_proxy(&self, id: i32) -> Result<()> {
        functions::remove_proxy(id, self.id())
            .await
            .map_err(Error::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX_SECRET: &str = "0123456789abcdef0123456789ABCDEF";

    fn mtproto(server: &str, port: u16, secret: &str) -> Proxy {
        Proxy {
            server: server.to_owned(),
            port,
            kind: ProxyKind::Mtproto {
                secret: secret.to_owned(),
            },
        }
    }

    #[test]
    fn validate_accepts_complete_proxy() {
        assert_eq!(mtproto("example.org", 443, HEX_SECRET).validate(), Ok(()));
    }

    #[test]
    fn validate_rejects_each_wrong_field() {
        let cases = [
            (mtproto("  ", 443, HEX_SECRET), InvalidProxyField::Server),
            (mtproto("host", 0, HEX_SECRET), InvalidProxyField::Port),
            (mtproto("host", 443, "abc"), InvalidProxyField::Secret),
        ];
        for (proxy, field) in cases {
            assert_eq!(proxy.validate(), Err(field), "proxy {proxy:?}");
        }
    }

    #[test]
    fn is_valid_secret_accepts_hex_and_base64() {
        for secret in [
            HEX_SECRET,
            "dd0123456789abcdef0123456789abcdef",
            "ASNFZ4mrze8BI0VniavN7w",
            "ASNFZ4mrze8BI0VniavN7w==",
            "7gEjRWeJq83vASNFZ4mrze9leGFtcGxlLm9yZw",
            "ab+/-_ab+/-_ab+/-_ab+/",
        ] {
            assert!(is_valid_secret(secret), "secret {secret:?}");
        }
    }

    #[test]
    fn is_valid_secret_rejects_other_text() {
        for secret in [
            "",
            "0123456789abcdef",
            "ASNFZ4mrze8BI0VniavN7!",
            "ASNFZ4mrze8BI0Vniav N7w",
            "ASNFZ4mrze8BI0VniavN7w===",
        ] {
            assert!(!is_valid_secret(secret), "secret {secret:?}");
        }
    }

    #[test]
    fn debug_hides_login_data() {
        let proxy = Proxy {
            server: "host".to_owned(),
            port: 1080,
            kind: ProxyKind::Socks5 {
                username: "alice".to_owned(),
                password: "hunter2".to_owned(),
            },
        };
        let text = format!("{proxy:?}");
        assert!(
            !text.contains("alice") && !text.contains("hunter2"),
            "{text}"
        );
    }

    #[test]
    fn tdlib_conversion_keeps_all_fields() {
        let kinds = [
            ProxyKind::Socks5 {
                username: "u".to_owned(),
                password: "p".to_owned(),
            },
            ProxyKind::Http {
                username: "u".to_owned(),
                password: "p".to_owned(),
                http_only: true,
            },
            ProxyKind::Mtproto {
                secret: HEX_SECRET.to_owned(),
            },
        ];
        for kind in kinds {
            let proxy = Proxy {
                server: "host".to_owned(),
                port: 65535,
                kind,
            };
            assert_eq!(Proxy::from(types::Proxy::from(proxy.clone())), proxy);
        }
    }
}
