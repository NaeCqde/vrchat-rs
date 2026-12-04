//! VRChat's defaults on top of [`reqwest_toolkit`]: the API's base URL and the `User-Agent`.
//!
//! The client itself (retries, 429 handling, the 401 hook, the request interval, the clock a
//! test replaces) lives in [`reqwest_toolkit`] and is re-exported here unchanged, so a caller
//! needs one dependency: [`Client`], [`RetryPolicy`], [`RequestInterval`], [`Error`] and the
//! rest come from `vrchat_toolkit_api` as they did before, with VRChat's values as the defaults.
//!
//! ```no_run
//! use vrchat_toolkit_api::Error;
//!
//! #[tokio::main(flavor = "current_thread")]
//! async fn main() -> Result<(), Error> {
//!     let mut client = vrchat_toolkit_api::builder().cookie("auth=...").build();
//!     let me: serde_json::Value = client.get("/users/me").send().await?.json()?;
//!     println!("{}", me["displayName"]);
//!     Ok(())
//! }
//! ```

pub use reqwest_toolkit::*;

use std::time::Duration;

/// The VRChat API, where [`builder`] sends a client unless it is given another base URL.
pub const DEFAULT_BASE_URL: &str = "https://api.vrchat.cloud/api/1";

/// `user_agent` of a client that was not given one: `vrchat-toolkit/<version>`.
#[must_use]
pub fn default_user_agent() -> String {
    format!("vrchat-toolkit/{}", env!("CARGO_PKG_VERSION"))
}

/// A [`ClientBuilder`] with VRChat's base URL, `User-Agent` and waits already set.
///
/// The waits are VRChat's, not [`reqwest_toolkit`]'s quieter defaults:
///
/// * one request per second (the interval)
/// * a 429 waits what `Retry-After` says (plus five seconds of margin, at most a day) or an
///   hour, whichever the answer gives, five waits in a row
/// * a 5xx or a communication error backs off from half a second up to thirty seconds, with
///   jitter, three attempts in all
///
/// All of it is scoped to `https://*.vrchat.cloud/*`: uploads to S3 go out without waiting,
/// and do not delay the API calls that do.
#[must_use]
pub fn builder() -> ClientBuilder {
    Client::builder()
        .base_url(DEFAULT_BASE_URL)
        .user_agent(default_user_agent())
        .retry(vrchat_retry())
        .interval(RequestInterval::new(Duration::from_secs(1)))
        .scope(vrchat_scope())
}

/// The retry policy VRChat's clients start with: see [`builder`].
#[must_use]
pub fn vrchat_retry() -> RetryPolicy {
    RetryPolicy {
        max_attempts: 3,
        base_delay: Duration::from_millis(500),
        max_delay: Duration::from_secs(30),
        jitter: true,
        // A 429 is waited out, so the hook may log in again after it without a pause.
        rate_limit_wait: Duration::from_secs(3600),
        rate_limit_tries: 5,
        retry_after_margin: Duration::from_secs(5),
        retry_after_max: Duration::from_secs(86_400),
        ..RetryPolicy::default()
    }
}

/// The URLs VRChat's clients wait for: the API host and its subdomains, nothing else.
#[must_use]
pub fn vrchat_scope() -> Scope {
    Scope::nothing()
        .include("https://*.vrchat.cloud/*")
        .expect("the pattern is one of VRChat's own hosts")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_builder_starts_at_vrchats_api() {
        let client = builder().build();
        assert_eq!(client.base_url(), DEFAULT_BASE_URL);
        assert_eq!(
            client.user_agent(),
            format!("vrchat-toolkit/{}", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn the_waits_are_vrchats_not_the_quiet_defaults() {
        let client = builder().build();
        assert_eq!(client.interval().min_interval, Duration::from_secs(1));
        assert_eq!(client.retry().rate_limit_wait, Duration::from_secs(3600));
        assert_eq!(client.retry().rate_limit_tries, 5);
        assert_eq!(client.retry().retry_after_margin, Duration::from_secs(5));
        assert_eq!(client.retry().max_attempts, 3);
        assert!(!client.scope().is_everything());
    }

    #[test]
    fn the_waits_are_scoped_to_vrchats_hosts() {
        let scope = vrchat_scope();
        assert!(scope.applies(&"https://api.vrchat.cloud/api/1/users/me".parse().unwrap()));
        assert!(scope.applies(&"https://files.vrchat.cloud/a".parse().unwrap()));
        assert!(
            !scope.applies(
                &"https://s3.us-east-1.amazonaws.com/bucket/key"
                    .parse()
                    .unwrap()
            ),
            "an upload to S3 must not be slowed down"
        );
    }

    #[test]
    fn the_base_url_is_the_one_the_clients_docs_name() {
        assert_eq!(client_url(""), "https://api.vrchat.cloud/api/1/users/me");
    }

    fn client_url(path: &str) -> String {
        builder().build().url(&format!("/users/me{path}")).unwrap()
    }
}
