//! EasyLive / Easy7 P2P V3 cloud authentication, mTLS client, broker signaling WebSocket,
//! and opt-in relay URL lookup.
//!
//! All country data and client mTLS certificates are embedded directly into the binary
//! via `include_str!` / `include_bytes!`, so Windows portable deployment has zero
//! missing certificate or area database files.
//! The UI can opt into storing sessions in the Windows credential vault.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use md5::{Digest as Md5Digest, Md5};
use rand::Rng;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use serde_json::{json, Value};
use sha1::Sha1;
use sha2::Sha256;
use std::collections::HashMap;
use std::io::{BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const AREAS_JSON: &str = include_str!("../../easylive_areas.json");

const CA_CHAIN_DEFAULT: &[u8] = include_bytes!("../../p2pCA/p2pv3-client-trust-chain.pem");
const CLIENT_CERT_DEFAULT: &[u8] = include_bytes!("../../p2pCA/p2pv3-client-cert.pem");
const CLIENT_KEY_DEFAULT: &[u8] = include_bytes!("../../p2pCA/p2pv3-client-key.pem");

const CA_CHAIN_TKM: &[u8] = include_bytes!("../../p2pCA/TKM/p2pv3-client-trust-chain.pem");
const CLIENT_CERT_TKM: &[u8] = include_bytes!("../../p2pCA/TKM/p2pv3-client-cert.pem");
const CLIENT_KEY_TKM: &[u8] = include_bytes!("../../p2pCA/TKM/p2pv3-client-key.pem");

pub const APP_INTL: (&str, &str, i32) = ("s11d6kpu7v", "ce6deolsizm44jnv", 101);
pub const APP_CN: (&str, &str, i32) = ("dmwgbhh5hm", "02pszqpz4x76mzl1", 100);
pub const VERIFY_ORDER: &str = "77d94f48289ac57d5b2f573e2de605a7";

pub const PHONE_TYPE: i32 = 3;
pub const PHONE_MODEL: &str = "Windows_default";
pub const PHONE_NAME: &str = "ChannelOne_VMS";
pub const PHONE_SYS_VERSION: &str = "11";
pub const APP_VERSION: &str = "8.20.0";
pub const DEFAULT_AREA_DOMAIN: &str = "sg-api.myviewcloud.com";
const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Country {
    pub name: String,
    pub abbr: String,
    pub iso: String,
    pub dial: String,
    pub area_type: i32,
    pub api_domain: String,
}

impl Country {
    pub fn label(&self) -> String {
        format!("{} (+{}, {})", self.name, self.dial, self.abbr)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudDevice {
    pub device_id: String,
    pub sn: String,
    pub name: String,
    pub conn_type: String,
    pub conn_sub_type: String,
    pub address: String,
    pub port: u16,
    pub channel_count: usize,
    pub real_channel_num: usize,
    pub online: Option<bool>,
    pub channels: Vec<(u16, String)>,
}

impl CloudDevice {
    pub fn resolved_channels(&self) -> Vec<(u16, String)> {
        if !self.channels.is_empty() {
            return self.channels.clone();
        }
        let n = self.real_channel_num.max(self.channel_count).max(1);
        (1..=n as u16)
            .map(|i| (i, format!("Channel {i:02}")))
            .collect()
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CloudAccount {
    pub account: String,
    pub country: Country,
    pub login_id: String,
    pub user_id: String,
    pub token: String,
    pub api_domain: String,
    pub relay_web: String,
    pub mqtt_web: String,
    pub client_uuid: String,
    #[serde(skip)]
    pub devices: Vec<CloudDevice>,
}

impl CloudAccount {
    pub fn authenticated(&self) -> bool {
        !self.token.is_empty() && !self.login_id.is_empty() && !self.api_domain.is_empty()
    }

    pub fn clear(&mut self) {
        self.token.clear();
        self.login_id.clear();
        self.user_id.clear();
        self.relay_web.clear();
        self.mqtt_web.clear();
        self.devices.clear();
    }
}

pub fn app_profile(country_abbr: &str) -> (&'static str, &'static str, i32) {
    if country_abbr.eq_ignore_ascii_case("CN") {
        APP_CN
    } else {
        APP_INTL
    }
}

pub fn normalize_host(value: &str) -> String {
    let mut host = value.trim();
    for prefix in ["https://", "http://", "wss://", "ws://"] {
        if host.len() >= prefix.len() && host[..prefix.len()].eq_ignore_ascii_case(prefix) {
            host = &host[prefix.len()..];
            break;
        }
    }
    host.split('/').next().unwrap_or("").trim().to_string()
}

pub fn generate_uuid_v4() -> String {
    let mut b = [0u8; 16];
    rand::thread_rng().fill(&mut b);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

pub fn load_countries() -> Vec<Country> {
    let parsed: Value = serde_json::from_str(AREAS_JSON).unwrap_or_else(|_| json!({}));
    let mut out = Vec::new();
    if let Some(arr) = parsed.get("countries").and_then(Value::as_array) {
        for item in arr {
            let api_domain = normalize_host(
                item.get("api_domain")
                    .and_then(Value::as_str)
                    .unwrap_or(DEFAULT_AREA_DOMAIN),
            );
            if api_domain.is_empty() {
                continue;
            }
            out.push(Country {
                name: item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("Unknown")
                    .to_string(),
                abbr: item
                    .get("abbr")
                    .and_then(Value::as_str)
                    .unwrap_or("SG")
                    .to_string(),
                iso: item
                    .get("iso")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                dial: match item.get("dial") {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Number(n)) => n.to_string(),
                    _ => String::new(),
                },
                area_type: item.get("area_type").and_then(Value::as_i64).unwrap_or(7) as i32,
                api_domain,
            });
        }
    }
    if out.is_empty() {
        out.push(Country {
            name: "Singapore".into(),
            abbr: "SG".into(),
            iso: "SGP".into(),
            dial: "65".into(),
            area_type: 7,
            api_domain: DEFAULT_AREA_DOMAIN.into(),
        });
    }
    out
}

/// Build the mTLS `rustls::ClientConfig` required by `*.myviewcloud.com` P2P V3 services.
pub fn build_mtls_config(country_abbr: &str) -> Result<Arc<ClientConfig>, String> {
    let (ca_pem, cert_pem, key_pem) = if country_abbr.eq_ignore_ascii_case("TM") {
        (CA_CHAIN_TKM, CLIENT_CERT_TKM, CLIENT_KEY_TKM)
    } else {
        (CA_CHAIN_DEFAULT, CLIENT_CERT_DEFAULT, CLIENT_KEY_DEFAULT)
    };

    let mut root_store = RootCertStore::empty();
    let mut ca_reader = BufReader::new(ca_pem);
    let ca_certs: Vec<CertificateDer<'static>> = rustls_pemfile::certs(&mut ca_reader)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to parse embedded EasyLive CA chain: {e}"))?;
    let (added, _) = root_store.add_parsable_certificates(ca_certs);
    if added == 0 {
        return Err("Embedded EasyLive CA chain contains no valid certificates.".into());
    }

    let mut cert_reader = BufReader::new(cert_pem);
    let client_certs: Vec<CertificateDer<'static>> = rustls_pemfile::certs(&mut cert_reader)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to parse embedded EasyLive client cert: {e}"))?;

    let mut key_reader = BufReader::new(key_pem);
    let client_key: PrivateKeyDer<'static> = rustls_pemfile::private_key(&mut key_reader)
        .map_err(|e| format!("Failed to parse embedded EasyLive client key: {e}"))?
        .ok_or_else(|| "Embedded EasyLive client key missing.".to_string())?;

    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("TLS protocol config error: {e}"))?
        .with_root_certificates(root_store)
        .with_client_auth_cert(client_certs, client_key)
        .map_err(|e| format!("mTLS client cert config error: {e}"))?;

    Ok(Arc::new(config))
}

pub fn sign_headers(
    body: &[u8],
    app_key: &str,
    app_secret: &str,
    phone_uuid: &str,
    token: Option<&str>,
    timestamp: Option<&str>,
    nonce: Option<&str>,
) -> Vec<(String, String)> {
    let mut md5 = Md5::new();
    md5.update(body);
    let content_md5 = hex::encode(md5.finalize());

    let ts = timestamp.map(str::to_string).unwrap_or_else(|| {
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        ms.to_string()
    });
    let n = nonce.map(str::to_string).unwrap_or_else(|| {
        let v: u32 = rand::thread_rng().gen_range(1..2_147_483_646);
        v.to_string()
    });

    let mut raw = format!(
        "Content={content_md5}&AppSecret={app_secret}&Timestamp={ts}&Nonce={n}&AppKey={app_key}"
    );
    if let Some(tok) = token {
        if !tok.is_empty() {
            raw.push_str("&Token=");
            raw.push_str(tok);
        }
    }
    let mut sha = Sha256::new();
    sha.update(raw.as_bytes());
    let sign = hex::encode(sha.finalize());

    let mut headers = vec![
        ("API-AppKey".into(), app_key.into()),
        ("API-Timestamp".into(), ts),
        ("API-Nonce".into(), n),
        ("API-Sign".into(), sign),
        ("phoneType".into(), PHONE_TYPE.to_string()),
        ("phoneModel".into(), PHONE_MODEL.into()),
        ("phoneName".into(), PHONE_NAME.into()),
        ("versionName".into(), APP_VERSION.into()),
        ("phoneUUID".into(), phone_uuid.into()),
        ("Content-Type".into(), "application/json".into()),
    ];
    if let Some(tok) = token {
        if !tok.is_empty() {
            headers.push(("API-Token".into(), tok.into()));
        }
    }
    headers
}

pub fn build_login_body(
    account: &str,
    password: &str,
    country: &Country,
    phone_uuid: &str,
    soft_type: i32,
) -> Value {
    let mut md5 = Md5::new();
    md5.update(password.as_bytes());
    let pw_md5 = hex::encode(md5.finalize());
    let phone_loc = if country.abbr.eq_ignore_ascii_case("CN") {
        String::new()
    } else {
        country.dial.clone()
    };
    json!({
        "sCaption": account.trim(),
        "verifyOrder": VERIFY_ORDER,
        "password": pw_md5,
        "language": 1,
        "soft_type": soft_type,
        "phoneUUID": phone_uuid,
        "phoneName": PHONE_NAME,
        "phoneType": PHONE_TYPE,
        "phoneModel": PHONE_MODEL,
        "phoneSysVersion": PHONE_SYS_VERSION,
        "phoneAPPVersion": APP_VERSION,
        "areaCode": country.area_type.to_string(),
        "domainAbbreviation": country.abbr.to_ascii_uppercase(),
        "phoneLocationCode": phone_loc,
    })
}

pub fn parse_devices(content: &Value) -> Vec<CloudDevice> {
    let items: &[Value] = if let Some(obj) = content.as_object() {
        obj.get("devList")
            .or_else(|| obj.get("hostList"))
            .or_else(|| obj.get("list"))
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    } else if let Some(arr) = content.as_array() {
        arr.as_slice()
    } else {
        &[]
    };

    let mut devices = Vec::new();
    for item in items {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let sn = obj
            .get("sn")
            .or_else(|| obj.get("deviceSN"))
            .or_else(|| obj.get("devSn"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if sn.is_empty() {
            continue;
        }
        let mut raw_entries: Vec<(Option<u64>, String)> = Vec::new();
        if let Some(ch_arr) = obj.get("channelList").and_then(Value::as_array) {
            for ch_item in ch_arr {
                if let Some(ch_obj) = ch_item.as_object() {
                    let raw_num = ch_obj
                        .get("num")
                        .or_else(|| ch_obj.get("channelNo"))
                        .or_else(|| ch_obj.get("channel"))
                        .and_then(value_as_u64);
                    let cap = ch_obj
                        .get("caption")
                        .or_else(|| ch_obj.get("name"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("")
                        .to_string();
                    raw_entries.push((raw_num, cap));
                }
            }
        }
        let zero_based = raw_entries.iter().any(|(n, _)| *n == Some(0));
        let mut parsed_ch = Vec::with_capacity(raw_entries.len());
        for (idx, (raw_num, cap)) in raw_entries.into_iter().enumerate() {
            let fallback = (idx + 1) as u16;
            let num = match raw_num {
                Some(n) if zero_based => (n + 1) as u16,
                Some(n) if n > 0 => n as u16,
                _ => fallback,
            };
            let label = if cap.is_empty() {
                format!("Channel {num:02}")
            } else {
                cap
            };
            parsed_ch.push((num, label));
        }
        let ch_count = obj
            .get("channelCount")
            .and_then(value_as_u64)
            .map(|v| v as usize)
            .filter(|&v| v > 0)
            .unwrap_or_else(|| parsed_ch.len().max(1));
        let real_ch = obj
            .get("realChannelNum")
            .and_then(value_as_u64)
            .map(|v| v as usize)
            .filter(|&v| v > 0)
            .unwrap_or(ch_count);
        let name = obj
            .get("caption")
            .or_else(|| obj.get("name"))
            .or_else(|| obj.get("deviceName"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| sn.clone());

        devices.push(CloudDevice {
            device_id: obj
                .get("id")
                .or_else(|| obj.get("hostId"))
                .map(value_to_string)
                .unwrap_or_default(),
            sn,
            name,
            conn_type: obj
                .get("connType")
                .and_then(Value::as_str)
                .unwrap_or("P2PV3")
                .trim()
                .to_string(),
            conn_sub_type: obj
                .get("connSubType")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string(),
            address: obj
                .get("devAddress")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string(),
            port: obj.get("port").and_then(value_as_u64).unwrap_or(0) as u16,
            channel_count: ch_count,
            real_channel_num: real_ch,
            online: None,
            channels: parsed_ch,
        });
    }
    devices
}

fn value_as_u64(v: &Value) -> Option<u64> {
    if let Some(n) = v.as_u64() {
        return Some(n);
    }
    if let Some(n) = v.as_i64() {
        return u64::try_from(n).ok();
    }
    v.as_str().and_then(|s| s.trim().parse::<u64>().ok())
}

fn value_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn split_host_port(host_and_port: &str, default_port: u16) -> (String, u16) {
    if let Some((h, p)) = host_and_port.rsplit_once(':') {
        if let Ok(port) = p.parse::<u16>() {
            return (h.to_string(), port);
        }
    }
    (host_and_port.to_string(), default_port)
}

fn decode_chunked(raw: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < raw.len() {
        let Some(crlf) = raw[pos..].windows(2).position(|w| w == b"\r\n") else {
            break;
        };
        let size_line = std::str::from_utf8(&raw[pos..pos + crlf])
            .map_err(|_| "Invalid chunked size header".to_string())?;
        let hex_part = size_line.split(';').next().unwrap_or("").trim();
        let chunk_len = usize::from_str_radix(hex_part, 16)
            .map_err(|_| format!("Invalid chunk length: {hex_part}"))?;
        pos += crlf + 2;
        if chunk_len == 0 {
            break;
        }
        if pos + chunk_len > raw.len() {
            out.extend_from_slice(&raw[pos..]);
            break;
        }
        out.extend_from_slice(&raw[pos..pos + chunk_len]);
        pos += chunk_len;
        if raw.get(pos..pos + 2) == Some(b"\r\n") {
            pos += 2;
        }
    }
    Ok(out)
}

fn http_post_raw<S: Read + Write>(
    stream: &mut S,
    host_header: &str,
    path: &str,
    headers: &[(String, String)],
    body: &[u8],
) -> Result<String, String> {
    let mut req = format!(
        "POST {path} HTTP/1.1\r\nHost: {host_header}\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    for (k, v) in headers {
        req.push_str(k);
        req.push_str(": ");
        req.push_str(v);
        req.push_str("\r\n");
    }
    req.push_str("\r\n");

    stream
        .write_all(req.as_bytes())
        .and_then(|_| stream.write_all(body))
        .and_then(|_| stream.flush())
        .map_err(|e| format!("Failed sending request to {host_header}: {e}"))?;

    let mut resp = Vec::new();
    let _ = stream.read_to_end(&mut resp);
    let Some(header_end) = resp.windows(4).position(|w| w == b"\r\n\r\n") else {
        return Err(format!("Incomplete HTTP response from {host_header}"));
    };
    let head_str = String::from_utf8_lossy(&resp[..header_end]);
    let body_bytes = &resp[header_end + 4..];

    let mut lines = head_str.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let status_code: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    if !(200..300).contains(&status_code) {
        return Err(format!("EasyLive server returned HTTP {status_code}."));
    }

    let mut is_chunked = false;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("transfer-encoding")
                && v.to_ascii_lowercase().contains("chunked")
            {
                is_chunked = true;
            }
        }
    }

    let decoded = if is_chunked {
        decode_chunked(body_bytes)?
    } else {
        body_bytes.to_vec()
    };
    Ok(String::from_utf8_lossy(&decoded).into_owned())
}

#[derive(Clone)]
pub struct EasyLiveClient {
    pub scheme: String,
    pub timeout: Duration,
}

impl Default for EasyLiveClient {
    fn default() -> Self {
        Self {
            scheme: "https".into(),
            timeout: Duration::from_secs(12),
        }
    }
}

impl EasyLiveClient {
    pub fn post_json(
        &self,
        host: &str,
        path: &str,
        payload: &Value,
        app_key: &str,
        app_secret: &str,
        phone_uuid: &str,
        token: Option<&str>,
        country_abbr: &str,
    ) -> Result<Value, String> {
        let clean = normalize_host(host);
        if clean.is_empty() {
            return Err("Missing EasyLive API host.".into());
        }
        let default_port = if self.scheme == "http" { 80 } else { 443 };
        let (hostname, port) = split_host_port(&clean, default_port);
        let body = serde_json::to_vec(payload).map_err(|e| e.to_string())?;
        let headers = sign_headers(&body, app_key, app_secret, phone_uuid, token, None, None);

        let addr = format!("{hostname}:{port}")
            .to_socket_addrs()
            .map_err(|e| format!("Unable to resolve EasyLive host ({hostname}): {e}"))?
            .next()
            .ok_or_else(|| format!("No IP address found for {hostname}"))?;

        let tcp = TcpStream::connect_timeout(&addr, self.timeout)
            .map_err(|e| format!("Unable to reach EasyLive server ({hostname}): {e}"))?;
        let _ = tcp.set_read_timeout(Some(self.timeout));
        let _ = tcp.set_write_timeout(Some(self.timeout));

        let host_hdr = if port == default_port {
            hostname.clone()
        } else {
            format!("{hostname}:{port}")
        };

        let raw = if self.scheme == "http" {
            let mut s = tcp;
            http_post_raw(&mut s, &host_hdr, path, &headers, &body)?
        } else {
            let tls_cfg = build_mtls_config(country_abbr)?;
            let server_name = ServerName::try_from(hostname.clone())
                .map_err(|_| format!("Invalid TLS server name: {hostname}"))?;
            let conn = ClientConnection::new(tls_cfg, server_name)
                .map_err(|e| format!("TLS handshake setup failed: {e}"))?;
            let mut tls = StreamOwned::new(conn, tcp);
            http_post_raw(&mut tls, &host_hdr, path, &headers, &body)?
        };

        let data: Value = serde_json::from_str(&raw)
            .map_err(|_| "Invalid JSON response from EasyLive server.".to_string())?;
        if !data.is_object() {
            return Err("Unexpected response format from EasyLive server.".into());
        }
        Ok(data)
    }

    pub fn fetch_area_map(
        &self,
        api_domain: &str,
        phone_uuid: &str,
    ) -> Result<HashMap<String, (i32, String)>, String> {
        let (app_key, app_secret, _) = APP_INTL;
        let resp = self.post_json(
            api_domain,
            "/p2ppro/rest/system/getAreaConfigList",
            &json!({}),
            app_key,
            app_secret,
            phone_uuid,
            None,
            "",
        )?;
        if resp.get("ret").and_then(Value::as_i64) != Some(0) {
            return Err(resp
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Failed to fetch EasyLive region list.")
                .to_string());
        }
        let mut map = HashMap::new();
        if let Some(list) = resp
            .get("content")
            .and_then(|c| c.get("areaList"))
            .and_then(Value::as_array)
        {
            for item in list {
                let dom = normalize_host(
                    item.get("p2pWebDomain")
                        .and_then(Value::as_str)
                        .unwrap_or(""),
                );
                if dom.is_empty() {
                    continue;
                }
                let atype = item.get("type").and_then(Value::as_i64).unwrap_or(0) as i32;
                let abbrs: Vec<String> = match item.get("abbreviations") {
                    Some(Value::String(s)) => serde_json::from_str(s).unwrap_or_default(),
                    Some(Value::Array(arr)) => arr
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect(),
                    _ => Vec::new(),
                };
                for ab in abbrs {
                    map.insert(ab.to_ascii_uppercase(), (atype, dom.clone()));
                }
            }
        }
        Ok(map)
    }

    pub fn login(
        &self,
        account: &str,
        password: &str,
        country: &Country,
        refresh_areas: bool,
    ) -> Result<CloudAccount, String> {
        let acct = account.trim();
        if acct.is_empty() || password.is_empty() {
            return Err("Enter both EasyLive account and password.".into());
        }
        let uid = generate_uuid_v4();
        let mut resolved = country.clone();
        if refresh_areas && !country.abbr.eq_ignore_ascii_case("CN") {
            let domain = if country.api_domain.is_empty() {
                DEFAULT_AREA_DOMAIN
            } else {
                &country.api_domain
            };
            if let Ok(area_map) = self.fetch_area_map(domain, &uid) {
                if let Some((atype, dom)) = area_map.get(&country.abbr.to_ascii_uppercase()) {
                    resolved.area_type = *atype;
                    resolved.api_domain = dom.clone();
                }
            }
        }

        let (app_key, app_secret, soft_type) = app_profile(&resolved.abbr);
        let body = build_login_body(acct, password, &resolved, &uid, soft_type);
        let resp = self.post_json(
            &resolved.api_domain,
            "/p2ppro/rest/user/login",
            &body,
            app_key,
            app_secret,
            &uid,
            None,
            &resolved.abbr,
        )?;
        if resp.get("ret").and_then(Value::as_i64) != Some(0) {
            let code = resp.get("ret").and_then(Value::as_i64).unwrap_or(-1);
            let detail = resp
                .get("content")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let msg = resp
                .get("message")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .unwrap_or_else(|| match code {
                    -11 => "Account or password is incorrect. Check your credentials and selected region.".into(),
                    -7 => "Enter both EasyLive account and password.".into(),
                    -37 => detail
                        .map(str::to_string)
                        .unwrap_or_else(|| "Invalid phone number format (omit leading 0).".into()),
                    1004 => "Account locked after too many failed attempts. Try again in 1 hour.".into(),
                    _ => detail
                        .map(str::to_string)
                        .unwrap_or_else(|| format!("Login rejected (code {code}).")),
                });
            return Err(msg);
        }
        let content = resp.get("content").cloned().unwrap_or_else(|| json!({}));
        let token = content
            .get("token")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let login_id = content
            .get("loginId")
            .map(value_to_string)
            .unwrap_or_default()
            .trim()
            .to_string();
        let user_id = content
            .get("SId")
            .or_else(|| content.get("sId"))
            .or_else(|| content.get("userId"))
            .map(value_to_string)
            .unwrap_or_default()
            .trim()
            .to_string();
        let caption = content
            .get("SCaption")
            .or_else(|| content.get("sCaption"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(acct)
            .to_string();
        if token.is_empty() || login_id.is_empty() {
            return Err("EasyLive login succeeded without a session token.".into());
        }

        // CLS_P2PV3User::RegiestClient signs without API-Token (CreateHttpHeader(..., false, ""))
        let reg = self.post_json(
            &resolved.api_domain,
            "/p2ppro/rest/client/registerClient",
            &json!({"deviceUUID": uid, "appKey": app_key}),
            app_key,
            app_secret,
            &uid,
            None,
            &resolved.abbr,
        )?;
        if reg.get("ret").and_then(Value::as_i64) != Some(0) {
            return Err(reg
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Client registration failed.")
                .to_string());
        }
        let reg_content = reg.get("content").cloned().unwrap_or_else(|| json!({}));
        let relay_web = normalize_host(
            reg_content
                .get("relayWeb")
                .and_then(Value::as_str)
                .unwrap_or(""),
        );
        let mqtt_web = normalize_host(
            reg_content
                .get("mqttWeb")
                .and_then(Value::as_str)
                .unwrap_or(""),
        );

        let _ = self.post_json(
            &resolved.api_domain,
            "/p2ppro/rest/client/confirmClientSecret",
            &json!({"deviceUUID": uid, "appKey": app_key}),
            app_key,
            app_secret,
            &uid,
            None,
            &resolved.abbr,
        );

        let mut session = CloudAccount {
            account: caption,
            country: resolved.clone(),
            login_id,
            user_id,
            token,
            api_domain: resolved.api_domain,
            relay_web,
            mqtt_web,
            client_uuid: uid,
            devices: Vec::new(),
        };
        session.devices = self.list_devices(&session)?;
        Ok(session)
    }

    pub fn list_devices(&self, account: &CloudAccount) -> Result<Vec<CloudDevice>, String> {
        if !account.authenticated() {
            return Err("Not signed in to EasyLive.".into());
        }
        let (app_key, app_secret, _) = app_profile(&account.country.abbr);
        let resp = self.post_json(
            &account.api_domain,
            "/p2ppro/rest/device/getHostListEx",
            &json!({"loginId": account.login_id, "userId": account.user_id}),
            app_key,
            app_secret,
            &account.client_uuid,
            Some(&account.token),
            &account.country.abbr,
        )?;
        if resp.get("ret").and_then(Value::as_i64) != Some(0) {
            return Err(resp
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Failed to fetch device list.")
                .to_string());
        }
        let mut devices = parse_devices(resp.get("content").unwrap_or(&Value::Null));
        if !account.mqtt_web.is_empty() {
            for dev in &mut devices {
                if let Ok(online) = self.device_online(account, &dev.sn) {
                    dev.online = Some(online);
                }
            }
        }
        Ok(devices)
    }

    pub fn device_online(&self, account: &CloudAccount, sn: &str) -> Result<bool, String> {
        if !account.authenticated() || account.mqtt_web.is_empty() {
            return Err("Missing EasyLive MQTT status endpoint.".into());
        }
        let (app_key, app_secret, _) = app_profile(&account.country.abbr);
        let resp = self.post_json(
            &account.mqtt_web,
            "/mqttweb/rest/mqtt/getDeviceStatus",
            &json!({"deviceSN": sn}),
            app_key,
            app_secret,
            &account.client_uuid,
            Some(&account.token),
            &account.country.abbr,
        )?;
        if resp.get("ret").and_then(Value::as_i64) != Some(0) {
            return Err(resp
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Unable to check device status.")
                .to_string());
        }
        let stat = resp
            .get("content")
            .and_then(|c| c.get("stat"))
            .and_then(value_as_u64)
            .unwrap_or(0);
        Ok(stat == 1)
    }

    pub fn get_relay_urls(
        &self,
        account: &CloudAccount,
        sn: &str,
        channels: &[(u16, u8)],
        is_vip: bool,
    ) -> Result<HashMap<(u16, u8), String>, String> {
        if !account.authenticated() || account.relay_web.is_empty() {
            return Err("Missing EasyLive relay endpoint.".into());
        }
        if channels.is_empty() {
            return Ok(HashMap::new());
        }
        let (app_key, app_secret, _) = app_profile(&account.country.abbr);
        let params: Vec<Value> = channels
            .iter()
            .map(|(ch, st)| {
                json!({
                    "channel": *ch,
                    "stream": *st,
                    "IsVIP": if is_vip { "1" } else { "0" }
                })
            })
            .collect();
        let resp = self.post_json(
            &account.relay_web,
            "/relayweb/rest/vision/play",
            &json!({"sn": sn, "params": params}),
            app_key,
            app_secret,
            &account.client_uuid,
            Some(&account.token),
            &account.country.abbr,
        )?;
        if resp.get("ret").and_then(Value::as_i64) != Some(0) {
            return Err(resp
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Cloud relay stream request rejected.")
                .to_string());
        }
        let mut urls = HashMap::new();
        if let Some(arr) = resp
            .get("content")
            .and_then(|c| c.get("params"))
            .and_then(Value::as_array)
        {
            for item in arr {
                let ep = item
                    .get("endpoint")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim();
                if ep.is_empty() {
                    continue;
                }
                let ch = item.get("channel").and_then(value_as_u64).unwrap_or(1) as u16;
                let st = item.get("stream").and_then(value_as_u64).unwrap_or(1) as u8;
                urls.insert((ch, st), ep.to_string());
            }
        }
        if urls.is_empty() {
            return Err("Cloud relay returned no stream endpoint.".into());
        }
        Ok(urls)
    }

    pub fn logout(&self, account: &mut CloudAccount) {
        if account.authenticated() {
            let (app_key, app_secret, soft_type) = app_profile(&account.country.abbr);
            let _ = self.post_json(
                &account.api_domain,
                "/p2ppro/rest/user/logOut",
                &json!({"phoneUUID": account.client_uuid, "softType": soft_type}),
                app_key,
                app_secret,
                &account.client_uuid,
                Some(&account.token),
                &account.country.abbr,
            );
        }
        account.clear();
    }
}

pub fn broker_ws_url(relay_web: &str, sn: &str, client_id: &str) -> String {
    let host = normalize_host(relay_web);
    format!(
        "wss://{host}/relayweb/rest/p2p/broker/req?sn={}&clientid={}",
        url_encode(sn),
        url_encode(client_id)
    )
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

enum WsStream {
    Plain(TcpStream),
    Tls(StreamOwned<ClientConnection, TcpStream>),
}

impl WsStream {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) {
        match self {
            WsStream::Plain(s) => {
                let _ = s.set_read_timeout(timeout);
            }
            WsStream::Tls(t) => {
                let _ = t.get_mut().set_read_timeout(timeout);
            }
        }
    }
}

impl Read for WsStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            WsStream::Plain(s) => s.read(buf),
            WsStream::Tls(t) => t.read(buf),
        }
    }
}

impl Write for WsStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            WsStream::Plain(s) => s.write(buf),
            WsStream::Tls(t) => t.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            WsStream::Plain(s) => s.flush(),
            WsStream::Tls(t) => t.flush(),
        }
    }
}

/// Minimal RFC 6455 WebSocket client over `rustls` mTLS (or plain TCP for `ws://`).
pub struct BrokerWebSocket {
    stream: WsStream,
    buf: Vec<u8>,
    pub closed: bool,
}

impl BrokerWebSocket {
    pub fn connect(url: &str, country_abbr: &str, timeout: Duration) -> Result<Self, String> {
        let (is_wss, rest) = if let Some(r) = url.strip_prefix("wss://") {
            (true, r)
        } else if let Some(r) = url.strip_prefix("ws://") {
            (false, r)
        } else {
            return Err("Unsupported broker URL scheme.".into());
        };
        let (authority, path) = match rest.find('/') {
            Some(idx) => (&rest[..idx], &rest[idx..]),
            None => (rest, "/"),
        };
        let default_port = if is_wss { 443 } else { 80 };
        let (host, port) = split_host_port(authority, default_port);

        let addr = format!("{host}:{port}")
            .to_socket_addrs()
            .map_err(|e| format!("Failed to resolve broker host {host}: {e}"))?
            .next()
            .ok_or_else(|| format!("No address for broker host {host}"))?;

        let tcp = TcpStream::connect_timeout(&addr, timeout)
            .map_err(|e| format!("Failed connecting to P2P broker {host}: {e}"))?;
        let _ = tcp.set_read_timeout(Some(timeout));
        let _ = tcp.set_write_timeout(Some(timeout));

        let mut stream = if is_wss {
            let tls_cfg = build_mtls_config(country_abbr)?;
            let server_name = ServerName::try_from(host.clone())
                .map_err(|_| format!("Invalid broker hostname: {host}"))?;
            let conn = ClientConnection::new(tls_cfg, server_name)
                .map_err(|e| format!("Broker TLS error: {e}"))?;
            WsStream::Tls(StreamOwned::new(conn, tcp))
        } else {
            WsStream::Plain(tcp)
        };

        let mut key_raw = [0u8; 16];
        rand::thread_rng().fill(&mut key_raw);
        let ws_key = B64.encode(key_raw);
        let mut sha1 = Sha1::new();
        sha1.update(ws_key.as_bytes());
        sha1.update(WS_GUID.as_bytes());
        let expected_accept = B64.encode(sha1.finalize());

        let host_hdr = if port == default_port {
            host.clone()
        } else {
            format!("{host}:{port}")
        };
        let req = format!(
            "GET {path} HTTP/1.1\r\n\
             Host: {host_hdr}\r\n\
             Upgrade: websocket\r\n\
             Connection: Upgrade\r\n\
             Sec-WebSocket-Key: {ws_key}\r\n\
             Sec-WebSocket-Version: 13\r\n\r\n"
        );
        stream
            .write_all(req.as_bytes())
            .and_then(|_| stream.flush())
            .map_err(|e| format!("Broker WebSocket handshake write failed: {e}"))?;

        let mut resp = Vec::new();
        let mut tmp = [0u8; 4096];
        let header_end = loop {
            if let Some(pos) = resp.windows(4).position(|w| w == b"\r\n\r\n") {
                break pos;
            }
            if resp.len() > 16384 {
                return Err("P2P broker handshake headers too large.".into());
            }
            let n = stream
                .read(&mut tmp)
                .map_err(|e| format!("Broker WebSocket handshake read failed: {e}"))?;
            if n == 0 {
                return Err("P2P broker closed during WebSocket handshake.".into());
            }
            resp.extend_from_slice(&tmp[..n]);
        };

        let head = String::from_utf8_lossy(&resp[..header_end]);
        let mut lines = head.split("\r\n");
        let status = lines.next().unwrap_or("");
        if !status.contains(" 101 ") {
            return Err(format!("P2P broker rejected signaling upgrade ({status})."));
        }
        let mut accept_ok = false;
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim().eq_ignore_ascii_case("sec-websocket-accept")
                    && v.trim() == expected_accept
                {
                    accept_ok = true;
                }
            }
        }
        if !accept_ok {
            return Err("Invalid WebSocket accept key from P2P broker.".into());
        }

        let leftover = resp[header_end + 4..].to_vec();
        Ok(Self {
            stream,
            buf: leftover,
            closed: false,
        })
    }

    fn send_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<(), String> {
        if self.closed {
            return Err("Broker WebSocket is closed.".into());
        }
        let mut mask = [0u8; 4];
        rand::thread_rng().fill(&mut mask);
        let len = payload.len();
        let mut frame = Vec::with_capacity(len + 14);
        frame.push(0x80 | (opcode & 0x0f));
        if len < 126 {
            frame.push(0x80 | (len as u8));
        } else if len < 65536 {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            frame.push(0x80 | 127);
            frame.extend_from_slice(&(len as u64).to_be_bytes());
        }
        frame.extend_from_slice(&mask);
        for (i, b) in payload.iter().enumerate() {
            frame.push(b ^ mask[i & 3]);
        }
        self.stream
            .write_all(&frame)
            .and_then(|_| self.stream.flush())
            .map_err(|e| format!("Broker WebSocket send failed: {e}"))
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        self.send_frame(0x1, text.as_bytes())
    }

    pub fn send_json(&mut self, value: &Value) -> Result<(), String> {
        let s = serde_json::to_string(value).map_err(|e| e.to_string())?;
        self.send_text(&s)
    }

    fn read_exact_until(&mut self, n: usize, deadline: Instant) -> Result<Vec<u8>, std::io::Error> {
        while self.buf.len() < n {
            let now = Instant::now();
            if now >= deadline {
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "timeout"));
            }
            let rem = (deadline - now).min(Duration::from_millis(250));
            self.stream.set_read_timeout(Some(rem));
            let mut tmp = [0u8; 4096];
            match self.stream.read(&mut tmp) {
                Ok(0) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "eof",
                    ))
                }
                Ok(k) => self.buf.extend_from_slice(&tmp[..k]),
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
        Ok(self.buf.drain(..n).collect())
    }

    /// Receive one text message, returning `Ok(None)` on timeout or `Err` on EOF/error.
    pub fn recv_text(&mut self, timeout: Duration) -> Result<Option<String>, String> {
        if self.closed {
            return Err("Broker WebSocket closed.".into());
        }
        let deadline = Instant::now() + timeout;
        let mut msg = Vec::new();
        loop {
            let hdr = match self.read_exact_until(2, deadline) {
                Ok(h) => h,
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => return Ok(None),
                Err(_) => {
                    self.closed = true;
                    return Err("Broker WebSocket closed.".into());
                }
            };
            let fin = (hdr[0] & 0x80) != 0;
            let opcode = hdr[0] & 0x0f;
            let masked = (hdr[1] & 0x80) != 0;
            let mut len = (hdr[1] & 0x7f) as usize;
            if len == 126 {
                let ext = self
                    .read_exact_until(2, deadline)
                    .map_err(|_| "Broker frame header truncated".to_string())?;
                len = u16::from_be_bytes([ext[0], ext[1]]) as usize;
            } else if len == 127 {
                let ext = self
                    .read_exact_until(8, deadline)
                    .map_err(|_| "Broker frame header truncated".to_string())?;
                len = u64::from_be_bytes([
                    ext[0], ext[1], ext[2], ext[3], ext[4], ext[5], ext[6], ext[7],
                ]) as usize;
            }
            if len > 4 * 1024 * 1024 {
                self.closed = true;
                return Err("Broker WebSocket frame too large.".into());
            }
            let mask_key = if masked {
                Some(
                    self.read_exact_until(4, deadline)
                        .map_err(|_| "Broker mask truncated".to_string())?,
                )
            } else {
                None
            };
            let mut payload = self
                .read_exact_until(len, deadline)
                .map_err(|_| "Broker payload truncated".to_string())?;
            if let Some(m) = mask_key {
                for (i, b) in payload.iter_mut().enumerate() {
                    *b ^= m[i & 3];
                }
            }
            match opcode {
                0x8 => {
                    self.closed = true;
                    return Err("Broker closed connection.".into());
                }
                0x9 => {
                    let _ = self.send_frame(0xA, &payload);
                    continue;
                }
                0xA => continue,
                0x0 | 0x1 | 0x2 => {
                    msg.extend_from_slice(&payload);
                    if fin {
                        return Ok(Some(String::from_utf8_lossy(&msg).into_owned()));
                    }
                }
                _ => {}
            }
        }
    }

    pub fn close(&mut self) {
        if !self.closed {
            let _ = self.send_frame(0x8, &[]);
            self.closed = true;
        }
    }
}

impl Drop for BrokerWebSocket {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn embedded_countries_and_mtls_certs_load() {
        let countries = load_countries();
        assert!(countries.len() >= 200, "expected >=200 countries, got {}", countries.len());
        assert!(countries.iter().any(|c| c.abbr == "SG"));
        assert!(countries.iter().any(|c| c.abbr == "TH"));
        assert!(countries.iter().any(|c| c.abbr == "US"));
        assert!(countries.iter().any(|c| c.abbr == "CN"));

        assert!(build_mtls_config("SG").is_ok());
        assert!(build_mtls_config("TM").is_ok());
    }

    #[test]
    fn signing_headers_match_sha256_formula() {
        let body = br#"{"hello":"world"}"#;
        let hdrs = sign_headers(
            body,
            "s11d6kpu7v",
            "ce6deolsizm44jnv",
            "uuid-123",
            Some("tok-99"),
            Some("1700000000000"),
            Some("42"),
        );
        let map: HashMap<String, String> = hdrs.into_iter().collect();
        let mut md5 = Md5::new();
        md5.update(body);
        let md5_hex = hex::encode(md5.finalize());
        let expected_raw = format!(
            "Content={md5_hex}&AppSecret=ce6deolsizm44jnv&Timestamp=1700000000000&Nonce=42&AppKey=s11d6kpu7v&Token=tok-99"
        );
        let mut sha = Sha256::new();
        sha.update(expected_raw.as_bytes());
        assert_eq!(map.get("API-Sign").unwrap(), &hex::encode(sha.finalize()));
        assert_eq!(map.get("API-Token").unwrap(), "tok-99");
    }

    #[test]
    fn mock_http_login_sync_relay_logout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let host = format!("127.0.0.1:{port}");
        let host_clone = host.clone();

        let srv = thread::spawn(move || {
            for _ in 0..7 {
                let (mut sock, _) = listener.accept().unwrap();
                let mut buf = [0u8; 8192];
                let n = sock.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]);
                let first = req.lines().next().unwrap_or("");
                let path = first.split_whitespace().nth(1).unwrap_or("");
                let has_token = req
                    .lines()
                    .any(|l| l.to_ascii_lowercase().starts_with("api-token:"));
                let resp_json = match path {
                    "/p2ppro/rest/user/login" => json!({
                        "ret": 0,
                        "content": {"token": "tok-abc", "loginId": "L1", "SId": "U1", "SCaption": "demo@example.com"}
                    }),
                    "/p2ppro/rest/client/registerClient" => {
                        assert!(
                            !has_token,
                            "registerClient must not send API-Token (server rejects with 101 invalid param)"
                        );
                        json!({
                            "ret": 0,
                            "content": {"relayWeb": host_clone, "mqttWeb": host_clone}
                        })
                    }
                    "/p2ppro/rest/client/confirmClientSecret" => {
                        assert!(!has_token, "confirmClientSecret must not send API-Token");
                        json!({"ret": 0})
                    }
                    "/p2ppro/rest/device/getHostListEx" => {
                        assert!(has_token, "getHostListEx requires API-Token");
                        json!({
                            "ret": 0,
                            "content": {
                                "devList": [{
                                    "id": "d1",
                                    "sn": "SN123456",
                                    "caption": "Main NVR",
                                    "channelCount": 12,
                                    "channelList": [
                                        {"num": 0, "caption": "Front Gate"},
                                        {"num": 1, "caption": "Lobby"}
                                    ]
                                }]
                            }
                        })
                    }
                    "/mqttweb/rest/mqtt/getDeviceStatus" => json!({"ret": 0, "content": {"stat": 1}}),
                    "/relayweb/rest/vision/play" => json!({
                        "ret": 0,
                        "content": {"params": [{"channel": 1, "stream": 1, "endpoint": "rtmp://relay.example/live/1"}]}
                    }),
                    "/p2ppro/rest/user/logOut" => json!({"ret": 0}),
                    _ => json!({"ret": -1, "message": "unknown"}),
                };
                let body = resp_json.to_string();
                let http = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                sock.write_all(http.as_bytes()).unwrap();
            }
        });

        let client = EasyLiveClient {
            scheme: "http".into(),
            timeout: Duration::from_secs(5),
        };
        let country = Country {
            name: "Singapore".into(),
            abbr: "SG".into(),
            iso: "SGP".into(),
            dial: "65".into(),
            area_type: 7,
            api_domain: host,
        };

        let mut acct = client.login("demo@example.com", "secret", &country, false).unwrap();
        assert!(acct.authenticated());
        assert_eq!(acct.devices.len(), 1);
        assert_eq!(acct.devices[0].sn, "SN123456");
        assert_eq!(acct.devices[0].online, Some(true));
        assert_eq!(
            acct.devices[0].channels,
            vec![(1, "Front Gate".to_string()), (2, "Lobby".to_string())]
        );

        let relay = client.get_relay_urls(&acct, "SN123456", &[(1, 1)], false).unwrap();
        assert_eq!(relay.get(&(1, 1)).unwrap(), "rtmp://relay.example/live/1");

        client.logout(&mut acct);
        assert!(!acct.authenticated());
        assert!(acct.token.is_empty());

        srv.join().unwrap();
    }

    #[test]
    fn mock_broker_websocket_roundtrip() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();

        let srv = thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = sock.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]);
            let key = req
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.trim().eq_ignore_ascii_case("sec-websocket-key").then(|| v.trim().to_string())
                })
                .unwrap();
            let mut sha1 = Sha1::new();
            sha1.update(key.as_bytes());
            sha1.update(WS_GUID.as_bytes());
            let accept = B64.encode(sha1.finalize());
            let upgrade = format!(
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
            );
            sock.write_all(upgrade.as_bytes()).unwrap();

            // Send an unmasked text frame from server
            let payload = br#"{"method":"startP2P","param":{"session":"S1","token":"T1"}}"#;
            let mut frame = vec![0x81, payload.len() as u8];
            frame.extend_from_slice(payload);
            sock.write_all(&frame).unwrap();

            // Read masked client reply
            let mut reply = [0u8; 256];
            let rn = sock.read(&mut reply).unwrap();
            assert!(rn > 6);
        });

        let mut ws = BrokerWebSocket::connect(
            &format!("ws://127.0.0.1:{port}/relayweb/rest/p2p/broker/req?sn=SN1&clientid=C1"),
            "SG",
            Duration::from_secs(5),
        )
        .unwrap();
        let text = ws.recv_text(Duration::from_secs(2)).unwrap().unwrap();
        assert!(text.contains("startP2P"));
        ws.send_json(&json!({"method": "finishP2P", "param": {"result": 1, "useProxy": 0}}))
            .unwrap();
        ws.close();
        srv.join().unwrap();
    }

    #[test]
    fn chunked_http_errors_cn_profile_and_ws_ping_large_payload() {
        // CN vs INTL profile and phoneLocationCode
        assert_eq!(app_profile("CN").0, APP_CN.0);
        assert_eq!(app_profile("TH").0, APP_INTL.0);
        let cn = Country {
            name: "China".into(),
            abbr: "CN".into(),
            iso: "CHN".into(),
            dial: "86".into(),
            area_type: 1,
            api_domain: "cnapi.myviewcloud.com".into(),
        };
        let body_cn = build_login_body("alice", "pw", &cn, "u1", 100);
        assert_eq!(body_cn["phoneLocationCode"], "");
        let th = Country {
            name: "Thailand".into(),
            abbr: "TH".into(),
            iso: "THA".into(),
            dial: "66".into(),
            area_type: 7,
            api_domain: DEFAULT_AREA_DOMAIN.into(),
        };
        let body_th = build_login_body("bob", "pw", &th, "u2", 101);
        assert_eq!(body_th["phoneLocationCode"], "66");

        // Chunked transfer encoding + 500 error handling
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let srv = thread::spawn(move || {
            // Request 1: chunked JSON
            let (mut s1, _) = listener.accept().unwrap();
            let mut b = [0u8; 4096];
            let _ = s1.read(&mut b);
            let p1 = r#"{"ret":0,"content":"#;
            let p2 = r#"{"stat":1}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{}\r\n{:x}\r\n{}\r\n0\r\n\r\n",
                p1.len(),
                p1,
                p2.len(),
                p2
            );
            s1.write_all(resp.as_bytes()).unwrap();

            // Request 2: HTTP 500
            let (mut s2, _) = listener.accept().unwrap();
            let _ = s2.read(&mut b);
            s2.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 4\r\n\r\nfail")
                .unwrap();
        });
        let client = EasyLiveClient {
            scheme: "http".into(),
            timeout: Duration::from_secs(5),
        };
        let host = format!("127.0.0.1:{port}");
        let v = client
            .post_json(&host, "/test", &json!({}), "k", "s", "u", None, "SG")
            .unwrap();
        assert_eq!(v["content"]["stat"], 1);
        assert!(client
            .post_json(&host, "/fail", &json!({}), "k", "s", "u", None, "SG")
            .is_err());
        srv.join().unwrap();

        // WebSocket Ping->Pong + 300-byte (16-bit extended length) text frame
        let ws_l = TcpListener::bind("127.0.0.1:0").unwrap();
        let ws_p = ws_l.local_addr().unwrap().port();
        let long_msg = "X".repeat(300);
        let long_clone = long_msg.clone();
        let ws_srv = thread::spawn(move || {
            let (mut sock, _) = ws_l.accept().unwrap();
            let mut buf = [0u8; 4096];
            let n = sock.read(&mut buf).unwrap();
            let req = String::from_utf8_lossy(&buf[..n]);
            let key = req
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.trim()
                        .eq_ignore_ascii_case("sec-websocket-key")
                        .then(|| v.trim().to_string())
                })
                .unwrap();
            let mut sha1 = Sha1::new();
            sha1.update(key.as_bytes());
            sha1.update(WS_GUID.as_bytes());
            let accept = B64.encode(sha1.finalize());
            sock.write_all(
                format!(
                    "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
                )
                .as_bytes(),
            )
            .unwrap();

            // Send Ping (opcode 0x9, payload "hi")
            sock.write_all(&[0x89, 2, b'h', b'i']).unwrap();
            // Send 300-byte text frame (extended 16-bit length = 126)
            let mut big = vec![0x81, 126];
            big.extend_from_slice(&(long_clone.len() as u16).to_be_bytes());
            big.extend_from_slice(long_clone.as_bytes());
            sock.write_all(&big).unwrap();

            // Expect masked Pong (opcode 0xA -> first byte 0x8A)
            let mut pong = [0u8; 16];
            let pn = sock.read(&mut pong).unwrap();
            assert!(pn >= 6);
            assert_eq!(pong[0] & 0x0f, 0x0a);
        });
        let mut ws = BrokerWebSocket::connect(
            &format!("ws://127.0.0.1:{ws_p}/broker"),
            "SG",
            Duration::from_secs(5),
        )
        .unwrap();
        let got = ws.recv_text(Duration::from_secs(2)).unwrap().unwrap();
        assert_eq!(got, long_msg);
        ws.close();
        ws_srv.join().unwrap();
    }

    #[test]
    fn live_mtls_get_area_config_list_against_easylive_cloud() {
        let client = EasyLiveClient::default();
        let uid = generate_uuid_v4();
        let areas = client
            .fetch_area_map(DEFAULT_AREA_DOMAIN, &uid)
            .expect("Live mTLS request to sg-api.myviewcloud.com should succeed");
        assert!(areas.contains_key("SG"), "Expected SG in live EasyLive area map");
        assert!(areas.contains_key("US"), "Expected US in live EasyLive area map");

        // Regression test: APP_VERSION ("8.20.0") must pass EasyLive's version gate
        // (older versions like "1.0.0" fail with ret 2007 "ip no auth login").
        let th = Country {
            name: "Thailand".into(),
            abbr: "TH".into(),
            iso: "THA".into(),
            dial: "66".into(),
            area_type: 7,
            api_domain: DEFAULT_AREA_DOMAIN.into(),
        };
        let err = client
            .login("nonexistent_probe_xyz_99@example.com", "wrong_pass", &th, false)
            .expect_err("Nonexistent account must fail auth");
        assert!(
            !err.to_ascii_lowercase().contains("ip no auth"),
            "EasyLive rejected client version with 2007: {err}"
        );
        assert!(
            err.contains("Account or password is incorrect"),
            "Expected real credential rejection (-11), got: {err}"
        );
    }
}
