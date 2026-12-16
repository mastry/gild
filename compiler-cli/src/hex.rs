// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2024 The Gleam contributors

use ecow::EcoString;

const READONLY_API_ENV_NAME: &str = "HEXPM_READ_API_KEY";

/// Read a Hex API key from the `HEXPM_READ_API_KEY` environment variable, if one
/// is set.
///
/// This is used to authenticate otherwise anonymous requests to the Hex
/// repository, for dependency resolution and package downloads.
pub fn read_env_readonly_api_key() -> Option<hexpm::Credentials> {
    api_key_credentials(&std::env::var(READONLY_API_ENV_NAME).unwrap_or_default())
}

fn api_key_credentials(api_key: &str) -> Option<hexpm::Credentials> {
    let api_key = api_key.trim();
    if api_key.is_empty() {
        None
    } else {
        Some(hexpm::Credentials::ApiKey(EcoString::from(api_key)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_key_credentials_trims_surrounding_whitespace() {
        assert_eq!(
            api_key_credentials("  secret\n"),
            Some(hexpm::Credentials::ApiKey("secret".into())),
        );
    }

    #[test]
    fn api_key_credentials_blank_is_none() {
        assert_eq!(api_key_credentials("  \n"), None);
    }
}
