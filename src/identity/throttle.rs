//! Limits on failed password sign-ins (I3 in okf/architecture/identity.md).

use crate::identity::account::normalize_email;
use laravel::rate_limit::Limit;

/// The window of a [`Throttle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// One minute.
    Minute,
    /// One hour.
    Hour,
}

/// One limit on failed password sign-ins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Throttle {
    /// The counter's key.
    pub key: String,
    /// Failed attempts allowed in the window.
    pub max_failures: u32,
    /// The window.
    pub window: Window,
}

/// The limits on failed password sign-ins for one address and client IP.
///
/// * address and IP: 5 a minute, against guessing one password;
/// * IP: 50 a minute, against trying many addresses from one client;
/// * address: 20 an hour, against guessing from many clients.
///
/// The address is compared without case and surrounding spaces, so
/// `A@x` and ` a@x` share their counters.
#[must_use]
pub fn sign_in_throttles(email: &str, ip: &str) -> [Throttle; 3] {
    let email = normalize_email(email);
    [
        Throttle {
            key: format!("login:pair:{email}|{ip}"),
            max_failures: 5,
            window: Window::Minute,
        },
        Throttle {
            key: format!("login:ip:{ip}"),
            max_failures: 50,
            window: Window::Minute,
        },
        Throttle {
            key: format!("login:email:{email}"),
            max_failures: 20,
            window: Window::Hour,
        },
    ]
}

impl Throttle {
    /// The limit in the form of Laravel's rate limiter.
    pub const fn limit(&self) -> Limit {
        match self.window {
            Window::Minute => Limit::per_minute(self.max_failures),
            Window::Hour => Limit::per_hour(self.max_failures),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throttles_cover_the_pair_the_ip_and_the_address() {
        let [pair, ip, email] = sign_in_throttles(" A@Example.test ", "10.0.0.1");
        assert_eq!(
            pair,
            Throttle {
                key: "login:pair:a@example.test|10.0.0.1".into(),
                max_failures: 5,
                window: Window::Minute
            }
        );
        assert_eq!(
            ip,
            Throttle {
                key: "login:ip:10.0.0.1".into(),
                max_failures: 50,
                window: Window::Minute
            }
        );
        assert_eq!(
            email,
            Throttle {
                key: "login:email:a@example.test".into(),
                max_failures: 20,
                window: Window::Hour
            }
        );
    }

    #[test]
    fn limits_follow_the_window() {
        let [pair, _, email] = sign_in_throttles("a@example.test", "10.0.0.1");
        assert_eq!(pair.limit(), Limit::per_minute(5));
        assert_eq!(email.limit(), Limit::per_hour(20));
    }
}
