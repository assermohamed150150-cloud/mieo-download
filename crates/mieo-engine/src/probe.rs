//! URL probing: HEAD request to learn filename, size, range support, expiry hints.

use crate::error::{EngineError, Result};

#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub final_url: String,
    pub filename: Option<String>,
    pub total_size: Option<u64>,
    pub supports_range: bool,
    pub content_type: Option<String>,
    pub expiry_hint: Option<String>, // human-readable reason the link may be temporary
}

pub fn http_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(60)))
        .user_agent("mieo-download/1.0")
        .build()
        .into()
}

/// Extract filename from Content-Disposition, handling UTF-8 filename*= and plain filename=.
pub fn filename_from_disposition(header: &str) -> Option<String> {
    // RFC 5987: filename*=UTF-8''%D9%85...
    for part in header.split(';') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("filename*=") {
            let v = v.trim_matches('"');
            if let Some(enc) = v.strip_prefix("UTF-8''") {
                if let Ok(decoded) = urlencoding_decode(enc) {
                    return Some(decoded);
                }
            }
        }
    }
    for part in header.split(';') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("filename=") {
            let v = v.trim_matches('"');
            if !v.is_empty() { return Some(v.to_string()); }
        }
    }
    None
}

pub fn urlencoding_decode(s: &str) -> std::result::Result<String, ()> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = u8::from_str_radix(&s[i + 1..i + 3], 16).map_err(|_| ())?;
            out.push(h);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| ())
}

/// Filename from the URL path, percent-decoded, keeping Arabic/Unicode names.
pub fn filename_from_url(u: &str) -> Option<String> {
    let parsed = url::Url::parse(u).ok()?;
    let seg = parsed.path_segments()?.filter(|s| !s.is_empty()).last()?;
    let decoded = urlencoding_decode(seg).unwrap_or_else(|_| seg.to_string());
    if decoded.is_empty() { None } else { Some(decoded) }
}

pub fn probe(u: &str, extra_headers: &[(String, String)]) -> Result<ProbeResult> {
    let agent = http_agent();
    let mut req = agent.head(u);
    for (k, v) in extra_headers {
        req = req.header(k, v);
    }
    let resp = match req.call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(code)) => {
            return match code {
                401 | 403 => Err(EngineError::ExpiredLink(
                    format!("الرابط يحتاج صلاحية أو انتهت صلاحيته (HTTP {code})"))),
                404 | 410 => Err(EngineError::ExpiredLink(format!("الملف غير موجود (HTTP {code})"))),
                _ => Err(EngineError::HttpStatus(code)),
            };
        }
        Err(e) => return Err(EngineError::from(e)),
    };
    let status = resp.status();
    if !(200..400).contains(&status.as_u16()) {
        return Err(EngineError::HttpStatus(status.as_u16()));
    }
    let headers = resp.headers();
    let get = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).map(|s| s.to_string());
    let total_size = get("content-length").and_then(|v| v.parse::<u64>().ok());
    let supports_range = get("accept-ranges").map(|v| v.eq_ignore_ascii_case("bytes")).unwrap_or(false);
    let content_type = get("content-type");
    let filename = get("content-disposition")
        .and_then(|d| filename_from_disposition(&d))
        .or_else(|| filename_from_url(u));
    // Expiry hints: signed URLs commonly carry Expires/X-Amz-Date params.
    let expiry_hint = ["Expires=", "X-Amz-Date=", "expire=", "expires=", "token=", "sig="]
        .iter().find(|p| u.contains(**p))
        .map(|_| "الرابط يبدو موقّتًا (يحتوي توقيعًا أو تاريخ انتهاء) وقد يتوقف بعد مدة".to_string());
    Ok(ProbeResult {
        final_url: u.to_string(),
        filename,
        total_size,
        supports_range,
        content_type,
        expiry_hint,
    })
}
