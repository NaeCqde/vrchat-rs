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

/// The VRChat API, where [`builder`] sends a client unless it is given another base URL.
pub const DEFAULT_BASE_URL: &str = "https://api.vrchat.cloud/api/1";

/// `user_agent` of a client that was not given one: `vrchat-toolkit/<version>`.
#[must_use]
pub fn default_user_agent() -> String {
    format!("vrchat-toolkit/{}", env!("CARGO_PKG_VERSION"))
}

/// A [`ClientBuilder`] with VRChat's base URL and `User-Agent` already set.
#[must_use]
pub fn builder() -> ClientBuilder {
    Client::builder()
        .base_url(DEFAULT_BASE_URL)
        .user_agent(default_user_agent())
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
    fn the_base_url_is_the_one_the_clients_docs_name() {
        assert_eq!(client_url(""), "https://api.vrchat.cloud/api/1/users/me");
    }

    fn client_url(path: &str) -> String {
        builder().build().url(&format!("/users/me{path}")).unwrap()
    }
}
