use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context};
use hickory_proto::op::{Message, MessageType, OpCode, Query};
use hickory_proto::rr::{Name, RecordType};
use reqwest::header::{ACCEPT, CONTENT_TYPE};

const DNS_MESSAGE: &str = "application/dns-message";
const CACHE_MIN: u64 = 30;
const CACHE_MAX: u64 = 600;

const ENDPOINTS: [(&str, Ipv4Addr); 4] = [
    ("cloudflare-dns.com", Ipv4Addr::new(1, 1, 1, 1)),
    ("dns.google", Ipv4Addr::new(8, 8, 8, 8)),
    ("dns.quad9.net", Ipv4Addr::new(9, 9, 9, 9)),
    ("dns.adguard-dns.com", Ipv4Addr::new(94, 140, 14, 14)),
];

#[derive(Clone)]
pub struct Doh {
    inner: Arc<Inner>,
}

struct Inner {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, CacheEntry>>,
}

struct CacheEntry {
    addresses: Vec<IpAddr>,
    expires: Instant,
}

impl Doh {
    pub fn new() -> anyhow::Result<Self> {
        let mut builder = reqwest::Client::builder()
            .timeout(Duration::from_secs(4))
            .connect_timeout(Duration::from_secs(3))
            .no_proxy()
            .user_agent("Joukaa/0.1");

        for (host, ip) in ENDPOINTS {
            builder = builder.resolve(host, SocketAddr::new(IpAddr::V4(ip), 443));
        }

        Ok(Self {
            inner: Arc::new(Inner {
                client: builder.build().context("creating DoH client")?,
                cache: Mutex::new(HashMap::new()),
            }),
        })
    }

    pub async fn resolve(&self, host: &str) -> anyhow::Result<Vec<IpAddr>> {
        if let Ok(ip) = host.parse::<IpAddr>() {
            return Ok(vec![ip]);
        }

        let key = host.to_ascii_lowercase();
        if let Some(addresses) = self.cached(&key) {
            return Ok(addresses);
        }

        let mut addresses = self.query(&key, RecordType::A).await.unwrap_or_default();
        if addresses.is_empty() {
            addresses = self.query(&key, RecordType::AAAA).await.unwrap_or_default();
        }

        if addresses.is_empty() {
            addresses = system_lookup(&key).await;
        }

        if addresses.is_empty() {
            return Err(anyhow!("no addresses for {host}"));
        }

        addresses.dedup();
        self.remember(&key, &addresses, CACHE_MIN);
        Ok(addresses)
    }

    fn cached(&self, host: &str) -> Option<Vec<IpAddr>> {
        let cache = self.inner.cache.lock().ok()?;
        let entry = cache.get(host)?;
        if entry.expires > Instant::now() {
            Some(entry.addresses.clone())
        } else {
            None
        }
    }

    fn remember(&self, host: &str, addresses: &[IpAddr], ttl: u64) {
        if let Ok(mut cache) = self.inner.cache.lock() {
            cache.insert(
                host.to_string(),
                CacheEntry {
                    addresses: addresses.to_vec(),
                    expires: Instant::now() + Duration::from_secs(ttl.clamp(CACHE_MIN, CACHE_MAX)),
                },
            );
        }
    }

    async fn query(&self, host: &str, record_type: RecordType) -> anyhow::Result<Vec<IpAddr>> {
        let name = Name::from_ascii(host).context("invalid DNS name")?;
        let query = Query::query(name, record_type);

        let mut message = Message::new(0, MessageType::Query, OpCode::Query);
        message.metadata.recursion_desired = true;
        message.add_query(query);
        let body = message.to_vec().context("building DNS query")?;

        let mut last_error = None;
        for (endpoint, _) in ENDPOINTS {
            let url = format!("https://{endpoint}/dns-query");
            let response = self
                .inner
                .client
                .post(&url)
                .header(CONTENT_TYPE, DNS_MESSAGE)
                .header(ACCEPT, DNS_MESSAGE)
                .body(body.clone())
                .send()
                .await;

            match response {
                Ok(response) => match response.error_for_status() {
                    Ok(response) => match response.bytes().await {
                        Ok(bytes) => {
                            let (addresses, ttl) = parse_response(&bytes)?;
                            if !addresses.is_empty() {
                                self.remember(host, &addresses, ttl);
                            }
                            return Ok(addresses);
                        }
                        Err(error) => last_error = Some(error.into()),
                    },
                    Err(error) => last_error = Some(error.into()),
                },
                Err(error) => last_error = Some(error.into()),
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow!("all DoH endpoints failed")))
    }
}

fn parse_response(bytes: &[u8]) -> anyhow::Result<(Vec<IpAddr>, u64)> {
    let message = Message::from_vec(bytes).context("invalid DNS response")?;
    let mut addresses = Vec::new();
    let mut ttl = CACHE_MAX;

    for record in &message.answers {
        if let Some(ip) = record.data.ip_addr() {
            addresses.push(ip);
        }
        ttl = ttl.min(u64::from(record.ttl));
    }

    addresses.dedup();
    Ok((addresses, ttl.max(CACHE_MIN)))
}

async fn system_lookup(host: &str) -> Vec<IpAddr> {
    match tokio::net::lookup_host((host, 0)).await {
        Ok(addresses) => {
            let mut result: Vec<IpAddr> = addresses.map(|address| address.ip()).collect();
            result.dedup();
            result
        }
        Err(_) => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_is_valid_dns() {
        let name = Name::from_ascii("example.com").unwrap();
        let mut message = Message::new(0, MessageType::Query, OpCode::Query);
        message.metadata.recursion_desired = true;
        message.add_query(Query::query(name, RecordType::A));

        let bytes = message.to_vec().unwrap();
        let parsed = Message::from_vec(&bytes).unwrap();
        assert_eq!(parsed.queries.len(), 1);
        assert_eq!(parsed.queries[0].query_type(), RecordType::A);
    }
}
