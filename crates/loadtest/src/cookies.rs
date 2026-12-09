//! The cookies of one virtual user: the session and `XSRF-TOKEN`, sent
//! back like a browser does on the same host.

use std::collections::BTreeMap;

/// Name to value; one jar per virtual user, one host per run.
#[derive(Debug, Default, Clone)]
pub struct Jar(BTreeMap<String, String>);

impl Jar {
    /// Takes one `Set-Cookie` header; `Max-Age=0` or an empty value removes
    /// the cookie.
    pub fn store(&mut self, set_cookie: &str) {
        let mut parts = set_cookie.split(';');
        let Some((name, value)) = parts.next().and_then(|pair| pair.split_once('=')) else {
            return;
        };
        let (name, value) = (name.trim(), value.trim());
        if name.is_empty() {
            return;
        }
        let expired = parts.any(|attribute| {
            let attribute = attribute.trim().to_ascii_lowercase();
            attribute == "max-age=0" || attribute.starts_with("max-age=-")
        });
        if expired || value.is_empty() {
            self.0.remove(name);
        } else {
            self.0.insert(name.to_owned(), value.to_owned());
        }
    }

    /// The `Cookie` header, or `None` without cookies.
    #[must_use]
    pub fn header(&self) -> Option<String> {
        (!self.0.is_empty()).then(|| {
            self.0
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect::<Vec<_>>()
                .join("; ")
        })
    }

    /// A cookie's raw value.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    /// The token for `X-XSRF-TOKEN`: the cookie `XSRF-TOKEN`, URL-decoded
    /// as JavaScript clients send it.
    #[must_use]
    pub fn xsrf_token(&self) -> Option<String> {
        self.get("XSRF-TOKEN").map(percent_decode)
    }
}

/// Decodes `%XX` sequences; anything else is kept as it is.
#[must_use]
pub fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|pair| std::str::from_utf8(pair).ok());
        match (bytes[i], hex.and_then(|hex| u8::from_str_radix(hex, 16).ok())) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_and_sends_cookies_sorted_by_name() {
        let mut jar = Jar::default();
        assert_eq!(jar.header(), None);
        jar.store("laravel_session=abc; path=/; httponly; samesite=lax");
        jar.store("XSRF-TOKEN=ey%3D%3D; expires=Wed, 09 Dec 2026 13:00:00 GMT; Max-Age=7200; path=/");
        assert_eq!(
            jar.header().as_deref(),
            Some("XSRF-TOKEN=ey%3D%3D; laravel_session=abc")
        );
        assert_eq!(jar.xsrf_token().as_deref(), Some("ey=="));
        jar.store("laravel_session=def; path=/");
        assert_eq!(jar.get("laravel_session"), Some("def"), "a new value replaces the old");
    }

    #[test]
    fn expired_empty_and_broken_cookies_are_dropped() {
        let mut jar = Jar::default();
        jar.store("a=1");
        jar.store("b=2");
        jar.store("c=3");
        jar.store("a=1; Max-Age=0");
        jar.store("b=; path=/");
        jar.store("c=3; max-age=-1");
        jar.store("no-equals-sign");
        jar.store("=nameless");
        assert_eq!(jar.header(), None);
        assert_eq!(jar.xsrf_token(), None);
    }

    #[test]
    fn percent_decoding_keeps_what_is_not_an_escape() {
        assert_eq!(percent_decode("a%2Fb%3d"), "a/b=");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz%4"), "%zz%4");
        assert_eq!(percent_decode("plain"), "plain");
    }
}
