use std::time::Duration;

use serde_json::Value;

pub const RELEASES_API: &str = "https://api.github.com/repos/mharits197/pc-power-monitor/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/mharits197/pc-power-monitor/releases/latest";

pub fn parse_latest(body: &str) -> Result<(String, String), String> {
    let v: Value = serde_json::from_str(body).map_err(|_| "Respons update tidak valid.".to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|x| x.as_str())
        .ok_or("Tag rilis tidak ditemukan.")?;
    let url = v
        .get("html_url")
        .and_then(|x| x.as_str())
        .filter(|u| u.starts_with("https://github.com/"))
        .unwrap_or(RELEASES_PAGE)
        .to_string();
    let version = tag.trim_start_matches('v').trim();
    if version.is_empty() {
        return Err("Tag rilis kosong.".into());
    }
    Ok((version.to_string(), url))
}

fn core_parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v')
        .split('-')
        .next()
        .unwrap_or("")
        .split('.')
        .map(|p| p.parse::<u64>().unwrap_or(0))
        .collect()
}

pub fn is_newer(current: &str, latest: &str) -> bool {
    if latest.contains('-') {
        return false;
    }
    let a = core_parts(current);
    let b = core_parts(latest);
    let len = a.len().max(b.len());
    for i in 0..len {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if y != x {
            return y > x;
        }
    }
    false
}

pub fn check_latest(current: &str) -> Result<Option<(String, String)>, String> {
    let body = ureq::get(RELEASES_API)
        .set("User-Agent", "pc-power-monitor")
        .timeout(Duration::from_secs(6))
        .call()
        .map_err(|_| "Gagal cek update. Cek koneksi internet.".to_string())?
        .into_string()
        .map_err(|_| "Respons update tidak terbaca.".to_string())?;
    let (version, url) = parse_latest(&body)?;
    Ok(is_newer(current, &version).then_some((version, url)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_latest_reads_tag_and_url() {
        let body = r#"{"tag_name":"v0.5.1","html_url":"https://github.com/mharits197/pc-power-monitor/releases/tag/v0.5.1"}"#;
        assert_eq!(
            parse_latest(body),
            Ok(("0.5.1".into(), "https://github.com/mharits197/pc-power-monitor/releases/tag/v0.5.1".into()))
        );
        assert!(parse_latest("{}").is_err());
    }

    #[test]
    fn semver_compare() {
        assert!(is_newer("0.5.0", "0.5.1"));
        assert!(is_newer("0.5.0", "0.10.0"));
        assert!(is_newer("v0.9.9", "v1.0.0"));
        assert!(!is_newer("0.5.0", "0.5.0"));
        assert!(!is_newer("0.5.0", "0.4.9"));
        assert!(!is_newer("0.5.0", "0.5.1-beta.1"));
    }
}
