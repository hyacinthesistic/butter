//! Where the server is: finds it in Roblox's log, asks ipinfo.io about it.

use std::net::IpAddr;

const SERVER_LINE: &str = "[FLog::Network] serverId:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub ip: IpAddr,
    pub port: u16,
}

/// `... [FLog::Network] serverId: 128.116.50.33|52152`
pub fn parse_server(line: &str) -> Option<Server> {
    let rest = line.split_once(SERVER_LINE)?.1.trim();
    let (ip, port) = rest.split_once('|')?;
    Some(Server {
        ip: ip.trim().parse().ok()?,
         port: port.trim().parse().ok()?,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region {
    pub city: Option<String>,
    pub region: Option<String>,
    pub country: Option<String>,
}

impl Region {
    pub fn label(&self) -> String {
        [&self.city, &self.region, &self.country]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
    }
}

/// `fetch` returns the body of a GET, so the network stays outside this
/// module. The address is a parsed `IpAddr`, so nothing else can end up in the URL.
pub fn lookup(ip: IpAddr, fetch: &dyn Fn(&str) -> Option<String>) -> Option<Region> {
    parse_region(&fetch(&format!("https://ipinfo.io/{ip}/json"))?)
}

pub fn parse_region(body: &str) -> Option<Region> {
    let json: serde_json::Value = serde_json::from_str(body).ok()?;
    if json.get("bogon").and_then(|v| v.as_bool()) == Some(true) {
        return None;
    }
    let text = |key: &str| json.get(key).and_then(|v| v.as_str()).map(str::to_string);
    let region = Region {
        city: text("city"),
        region: text("region"),
        country: text("country"),
    };
    (!region.label().is_empty()).then_some(region)
}

/// Reports each server once, so reconnect spam doesn't re-notify.
#[derive(Debug, Default)]
pub struct Tracker {
    last: Option<IpAddr>,
}

impl Tracker {
    pub fn feed_line(&mut self, line: &str) -> Option<Server> {
        let server = parse_server(line)?;
        if self.last == Some(server.ip) {
            return None;
        }
        self.last = Some(server.ip);
        Some(server)
    }

    /// Call when the player leaves the game.
    pub fn reset(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: &str = "2026-11-22T23:00:40.427Z,121.427864,e6ff0000,7 [FLog::Network] serverId: 128.116.50.33|52152";

    #[test]
    fn reads_the_server() {
        let s = parse_server(LINE).unwrap();
        assert_eq!(s.ip.to_string(), "128.116.50.33");
        assert_eq!(s.port, 52152);
    }

    #[test]
    fn ignores_other_lines() {
        assert!(parse_server("[FLog::Network] Time to disconnect replication data: 0").is_none());
    }

    #[test]
    fn reports_a_server_once() {
        let mut t = Tracker::default();
        assert!(t.feed_line(LINE).is_some());
        assert!(t.feed_line(LINE).is_none());
        t.reset();
        assert!(t.feed_line(LINE).is_some());
    }

    #[test]
    fn reads_an_ipinfo_reply() {
        let r = parse_region(r#"{"ip":"1.2.3.4","city":"Singapore","region":"Singapore","country":"SG"}"#).unwrap();
        assert_eq!(r.label(), "Singapore, Singapore, SG");
    }
}
