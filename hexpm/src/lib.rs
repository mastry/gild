// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gleam contributors

mod proto;

#[cfg(test)]
mod tests;

pub mod version;

use crate::proto::{signed::Signed, versions::Versions};
use bytes::buf::Buf;
use ecow::EcoString;
use flate2::read::GzDecoder;
use http::{Method, StatusCode};
use prost::Message;
use ring::digest::{SHA256, digest};
use std::{
    collections::HashMap,
    convert::{TryFrom, TryInto},
    io::Read,
};
use version::{Range, Version};
use x509_parser::prelude::FromDer;

#[derive(Debug, Clone)]
pub struct Config {
    /// Defaults to https://hex.pm/api/
    pub api_base: http::Uri,
    /// Defaults to https://repo.hex.pm/
    pub repository_base: http::Uri,
    /// Defaults to `hexdocs.pm`
    pub documentation_url: String,
}

impl Config {
    pub fn new() -> Self {
        Self {
            api_base: http::Uri::from_static("https://hex.pm/api/"),
            repository_base: http::Uri::from_static("https://repo.hex.pm/"),
            documentation_url: "hexdocs.pm".into(),
        }
    }

    fn repository_request(
        &self,
        method: http::Method,
        path_suffix: &str,
        credentials: Option<&Credentials>,
    ) -> http::request::Builder {
        RequestBuilder {
            builder: make_request(self.repository_base.clone(), method, path_suffix),
        }
        .read_credentials(credentials)
    }

    fn hexdocs_request(
        &self,
        method: http::Method,
        package: &str,
        path_suffix: &str,
        credentials: Option<&Credentials>,
    ) -> http::request::Builder {
        RequestBuilder {
            builder: make_request(
                http::Uri::try_from(format!(
                    "https://{}.{}",
                    package.replace("_", "-"),
                    self.documentation_url
                ))
                .expect("Url is valid"),
                method,
                path_suffix,
            ),
        }
        .read_credentials(credentials)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

struct RequestBuilder {
    builder: http::request::Builder,
}

impl RequestBuilder {
    pub fn read_credentials(self, credentials: Option<&Credentials>) -> http::request::Builder {
        let mut builder = self.builder;
        match credentials {
            Some(Credentials::OAuthAccessToken(token)) => {
                builder = builder.header("authorization", format!("Bearer {token}"));
            }
            Some(Credentials::ApiKey(key)) => {
                builder = builder.header("authorization", key.to_string());
            }
            None => (),
        }
        builder
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Credentials {
    // Short lived credential from OAuth
    OAuthAccessToken(EcoString),
    // Long lived API key
    ApiKey(EcoString),
}

fn make_request(
    base: http::Uri,
    method: http::Method,
    path_suffix: &str,
) -> http::request::Builder {
    let mut parts = base.into_parts();
    parts.path_and_query = Some(
        match parts.path_and_query {
            Some(path_and_query) => {
                let mut path = path_and_query.path().to_owned();
                if !path.ends_with('/') {
                    path.push('/');
                }
                path += path_suffix;

                // Drop query parameters
                path.try_into()
            }
            None => path_suffix.try_into(),
        }
        .expect("api_uri path"),
    );
    let uri = http::Uri::from_parts(parts).expect("api_uri building");
    http::Request::builder()
        .method(method)
        .uri(uri)
        .header("user-agent", USER_AGENT)
}

/// Create a request that get the names and versions of all of the packages on
/// the package registry.
///
/// https://github.com/hexpm/specifications/blob/main/registry-v2.md
pub fn repository_v2_get_versions_request(
    credentials: Option<&Credentials>,
    config: &Config,
) -> http::Request<Vec<u8>> {
    config
        .repository_request(Method::GET, "versions", credentials)
        .header("accept", "application/json")
        .body(vec![])
        .expect("get_repository_versions_request request")
}

/// Parse a request that gets the names and versions of all of the packages on
/// the package registry.
pub fn repository_v2_get_versions_response(
    response: http::Response<Vec<u8>>,
    public_key: &[u8],
) -> Result<HashMap<String, Vec<Version>>, ApiError> {
    let (parts, body) = response.into_parts();

    match parts.status {
        StatusCode::OK => (),
        status => return Err(ApiError::unexpected_response(status, body)),
    };

    let mut decoder = GzDecoder::new(body.reader());
    let mut body = Vec::new();
    decoder.read_to_end(&mut body).map_err(ApiError::Io)?;

    repository_v2_get_versions_body(&body, public_key)
}

/// Parse a signed binary message containing all of the packages on the package registry.
pub fn repository_v2_get_versions_body(
    protobuf_bytes: &Vec<u8>,
    public_key: &[u8],
) -> Result<HashMap<String, Vec<Version>>, ApiError> {
    let signed = Signed::decode(protobuf_bytes.as_slice()).map_err(ApiError::InvalidProtobuf)?;

    let payload =
        verify_payload(signed, public_key).map_err(|_| ApiError::IncorrectPayloadSignature)?;

    let versions = Versions::decode(payload.as_slice())
        .map_err(ApiError::InvalidProtobuf)?
        .packages
        .into_iter()
        .map(|package| {
            let parse_version = |version: &str| {
                let error = |_| ApiError::InvalidVersionFormat(version.to_string());
                Version::parse(version).map_err(error)
            };
            let versions = package
                .versions
                .iter()
                .map(|version| parse_version(version.as_str()))
                .collect::<Result<Vec<Version>, ApiError>>()?;
            Ok((package.name, versions))
        })
        .collect::<Result<HashMap<_, _>, ApiError>>()?;

    Ok(versions)
}

/// Create a request to get the information for a package in the repository.
///
/// https://github.com/hexpm/specifications/blob/main/registry-v2.md
///
pub fn repository_v2_get_package_request(
    name: &str,
    credentials: Option<&Credentials>,
    config: &Config,
) -> http::Request<Vec<u8>> {
    config
        .repository_request(Method::GET, &format!("packages/{name}"), credentials)
        .header("accept", "application/json")
        .body(vec![])
        .expect("get_package_request request")
}

/// Parse a response to get the information for a package in the repository.
///
pub fn repository_v2_get_package_response(
    response: http::Response<Vec<u8>>,
    public_key: &[u8],
) -> Result<Package, ApiError> {
    let (parts, body) = response.into_parts();

    match parts.status {
        StatusCode::OK => (),
        StatusCode::TOO_MANY_REQUESTS => return Err(ApiError::RateLimited),
        StatusCode::UNAUTHORIZED => return Err(ApiError::InvalidCredentials),
        StatusCode::FORBIDDEN => return Err(ApiError::NotFound),
        StatusCode::NOT_FOUND => return Err(ApiError::NotFound),
        status => {
            return Err(ApiError::unexpected_response(status, body));
        }
    };

    let mut decoder = GzDecoder::new(body.reader());
    let mut body = Vec::new();
    decoder.read_to_end(&mut body).map_err(ApiError::Io)?;

    repository_v2_package_parse_body(&body, public_key)
}

/// Parse a signed binary message containing the information for a package in the repository.
pub fn repository_v2_package_parse_body(
    protobuf_bytes: &Vec<u8>,
    public_key: &[u8],
) -> Result<Package, ApiError> {
    let signed = Signed::decode(protobuf_bytes.as_slice()).map_err(ApiError::InvalidProtobuf)?;

    let payload =
        verify_payload(signed, public_key).map_err(|_| ApiError::IncorrectPayloadSignature)?;

    let package =
        proto::package::Package::decode(payload.as_slice()).map_err(ApiError::InvalidProtobuf)?;
    let proto::package::Package {
        name,
        repository,
        advisories: proto_advisories,
        releases: proto_releases,
    } = package;

    let advisories = proto_advisories
        .into_iter()
        .map(proto_to_security_advisory)
        .collect::<Result<Vec<_>, _>>()?;
    let releases = proto_releases
        .into_iter()
        .map(|release| proto_to_release(release, &advisories))
        .collect::<Result<Vec<_>, _>>()?;
    let package = Package {
        name,
        repository,
        advisories,
        releases,
    };

    Ok(package)
}

/// Create a request to download a version of a package as a tarball
pub fn repository_get_package_tarball_request(
    name: &str,
    version: &str,
    credentials: Option<&Credentials>,
    config: &Config,
) -> http::Request<Vec<u8>> {
    config
        .repository_request(
            Method::GET,
            &format!("tarballs/{name}-{version}.tar"),
            credentials,
        )
        .header("accept", "application/x-tar")
        .body(vec![])
        .expect("get_package_tarball_request request")
}

/// Parse a response to download a version of a package as a tarball
///
pub fn repository_get_package_tarball_response(
    response: http::Response<Vec<u8>>,
    checksum: &[u8],
) -> Result<Vec<u8>, ApiError> {
    let (parts, body) = response.into_parts();
    match parts.status {
        StatusCode::OK => (),
        StatusCode::TOO_MANY_REQUESTS => return Err(ApiError::RateLimited),
        StatusCode::UNAUTHORIZED => return Err(ApiError::InvalidCredentials),
        StatusCode::FORBIDDEN => return Err(ApiError::NotFound),
        StatusCode::NOT_FOUND => return Err(ApiError::NotFound),
        status => {
            return Err(ApiError::unexpected_response(status, body));
        }
    };

    verify_tarball_checksum(&body, checksum)?;
    Ok(body)
}

pub fn repository_get_package_interface_request(
    name: &str,
    version: &str,
    credentials: Option<&Credentials>,
    config: &Config,
) -> http::Request<Vec<u8>> {
    config
        .hexdocs_request(
            Method::GET,
            name,
            &format!("{version}/package-interface.json"),
            credentials,
        )
        .header("accept", "application/json")
        .body(vec![])
        .expect("repository_get_package_interface_request request")
}

pub fn repository_get_package_interface_response(
    response: http::Response<Vec<u8>>,
) -> Result<String, ApiError> {
    let (parts, body) = response.into_parts();
    match parts.status {
        StatusCode::OK => (),
        StatusCode::FORBIDDEN => return Err(ApiError::NotFound),
        StatusCode::NOT_FOUND => return Err(ApiError::NotFound),
        status => {
            return Err(ApiError::unexpected_response(status, body));
        }
    };
    Ok(String::try_from(body).expect("valid UTF-8 from Hex"))
}

#[derive(Debug)]
pub enum ApiError {
    Io(std::io::Error),
    RateLimited,
    InvalidCredentials,
    UnexpectedResponse(StatusCode, String),
    IncorrectPayloadSignature,
    InvalidProtobuf(prost::DecodeError),
    InvalidVersionFormat(String),
    NotFound,
    IncorrectChecksum,
}

impl ApiError {
    fn unexpected_response(status: StatusCode, body: Vec<u8>) -> Self {
        ApiError::UnexpectedResponse(status, String::from_utf8_lossy(&body).to_string())
    }

    /// Returns `true` if the api error is [`NotFound`].
    ///
    /// [`NotFound`]: ApiError::NotFound
    pub fn is_not_found(&self) -> bool {
        matches!(self, Self::NotFound)
    }

    pub fn is_invalid_protobuf(&self) -> bool {
        matches!(self, Self::InvalidProtobuf(_))
    }

    pub fn summarise(&self) -> String {
        match self {
            ApiError::Io(error) => error.to_string(),
            ApiError::RateLimited => "The rate limit for the Hex API has been exceeded".into(),
            ApiError::InvalidCredentials => "Invalid authentication credentials".into(),
            ApiError::UnexpectedResponse(status_code, message) => {
                format!("An unexpected response was sent by Hex: {status_code}: {message}")
            }
            ApiError::IncorrectPayloadSignature => {
                "The payload signature does not match the downloaded payload".into()
            }
            ApiError::InvalidProtobuf(decode_error) => decode_error.to_string(),
            ApiError::InvalidVersionFormat(error) => format!("Unexpected version format {error}"),
            ApiError::NotFound => "Resource was not found".into(),
            ApiError::IncorrectChecksum => {
                "The downloaded data did not have the expected checksum".into()
            }
        }
    }
}

fn verify_tarball_checksum(tarball: &[u8], checksum: &[u8]) -> Result<(), ApiError> {
    if digest(&SHA256, tarball).as_ref() == checksum {
        Ok(())
    } else {
        Err(ApiError::IncorrectChecksum)
    }
}

fn proto_to_retirement_status(
    status: Option<proto::package::RetirementStatus>,
) -> Option<RetirementStatus> {
    status.map(|stat| RetirementStatus {
        message: stat.message().into(),
        reason: proto_to_retirement_reason(stat.reason()),
    })
}

fn proto_to_retirement_reason(reason: proto::package::RetirementReason) -> RetirementReason {
    use proto::package::RetirementReason::*;
    match reason {
        RetiredOther => RetirementReason::Other,
        RetiredInvalid => RetirementReason::Invalid,
        RetiredSecurity => RetirementReason::Security,
        RetiredDeprecated => RetirementReason::Deprecated,
        RetiredRenamed => RetirementReason::Renamed,
    }
}

fn proto_to_dependency(
    dependency: proto::package::Dependency,
) -> Result<(String, Dependency), ApiError> {
    let proto::package::Dependency {
        app,
        package,
        requirement,
        optional,
        repository,
    } = dependency;
    let requirement =
        Range::new(requirement.clone()).map_err(|_| ApiError::InvalidVersionFormat(requirement))?;
    Ok((
        package,
        Dependency {
            requirement,
            optional: optional.is_some(),
            app,
            repository,
        },
    ))
}

fn proto_to_release(
    release: proto::package::Release,
    package_advisories: &[SecurityAdvisory],
) -> Result<Release, ApiError> {
    let dependencies = release
        .dependencies
        .into_iter()
        .map(proto_to_dependency)
        .collect::<Result<HashMap<_, _>, _>>()?;
    let version =
        Version::try_from(release.version.as_str()).expect("valid version format from Hex");
    let security_advisories = release
        .advisory_indexes
        .iter()
        .map(|index| package_advisories[*index as usize].clone())
        .collect();
    Ok(Release {
        version,
        outer_checksum: release.outer_checksum.unwrap_or_default(),
        retirement_status: proto_to_retirement_status(release.retired),
        requirements: dependencies,
        security_advisories,
    })
}

fn proto_to_security_advisory(
    advisory: proto::package::SecurityAdvisory,
) -> Result<SecurityAdvisory, ApiError> {
    let proto::package::SecurityAdvisory {
        id,
        summary,
        aliases,
        api_url,
        cvss_score,
        html_url,
        severity,
    } = advisory;
    // We use this instead of just `SecurityAdvisory::severity()` to save `None`
    // state, since otherwise it will be lost.
    let cvss_rating = severity
        .and_then(|severity| severity.try_into().ok())
        .map(proto_to_advisory_severity);
    Ok(SecurityAdvisory {
        id,
        summary,
        html_url,
        cvss_rating,
        cvss_score,
        api_url,
        aliases,
    })
}

fn proto_to_advisory_severity(severity: proto::package::AdvisorySeverity) -> AdvisorySeverity {
    use proto::package::AdvisorySeverity::*;
    match severity {
        SeverityNone => AdvisorySeverity::None,
        SeverityLow => AdvisorySeverity::Low,
        SeverityMedium => AdvisorySeverity::Medium,
        SeverityHigh => AdvisorySeverity::High,
        SeverityCritical => AdvisorySeverity::Critical,
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Package {
    /// Name of package
    pub name: String,
    /// Name of repository
    pub repository: String,
    /// All releases of the package
    pub releases: Vec<Release>,
    /// All security advisories affecting any release of the package
    pub advisories: Vec<SecurityAdvisory>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Release {
    /// Release version
    pub version: Version,
    /// All dependencies of the release
    pub requirements: HashMap<String, Dependency>,
    /// If set the release is retired, a retired release should only be
    /// resolved if it has already been locked in a project
    pub retirement_status: Option<RetirementStatus>,
    /// sha256 checksum of outer package tarball
    /// required when encoding but optional when decoding
    pub outer_checksum: Vec<u8>,
    /// Security advisories affecting this release of the package
    pub security_advisories: Vec<SecurityAdvisory>,
}

impl Release {
    pub fn is_retired(&self) -> bool {
        self.retirement_status.is_some()
    }
}

#[derive(Debug, PartialEq, Eq, Clone, serde::Deserialize, serde::Serialize)]
pub struct RetirementStatus {
    pub reason: RetirementReason,
    pub message: String,
}

#[derive(Debug, PartialEq, Eq, Clone, serde::Deserialize, serde::Serialize)]
pub enum RetirementReason {
    #[serde(rename = "other")]
    Other,
    #[serde(rename = "invalid")]
    Invalid,
    #[serde(rename = "security")]
    Security,
    #[serde(rename = "deprecated")]
    Deprecated,
    #[serde(rename = "renamed")]
    Renamed,
}

impl RetirementReason {
    pub fn to_str(&self) -> &'static str {
        match self {
            RetirementReason::Other => "other",
            RetirementReason::Invalid => "invalid",
            RetirementReason::Security => "security",
            RetirementReason::Deprecated => "deprecated",
            RetirementReason::Renamed => "renamed",
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct SecurityAdvisory {
    /// Advisory identifier (e.g. GHSA-xxxx-xxxx-xxxx or CVE-xxxx-xxxxx)
    pub id: String,
    /// Short description of the advisory
    pub summary: String,
    /// OSV web URL for the advisory
    pub html_url: String,
    /// Severity of the advisory
    pub cvss_rating: Option<AdvisorySeverity>,
    /// CVSS score (0.0–10.0)
    pub cvss_score: Option<f32>,
    /// OSV API URL for the advisory
    pub api_url: String,
    /// Other identifiers for the same vulnerability (e.g. a CVE id when the
    /// primary id is a GHSA id, or vice versa).
    pub aliases: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
pub enum AdvisorySeverity {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "critical")]
    Critical,
}

impl AdvisorySeverity {
    pub fn to_str(&self) -> &'static str {
        match self {
            AdvisorySeverity::None => "none",
            AdvisorySeverity::Low => "low",
            AdvisorySeverity::Medium => "medium",
            AdvisorySeverity::High => "high",
            AdvisorySeverity::Critical => "critical",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Dependency {
    /// Version requirement of dependency
    pub requirement: Range,
    /// If true the package is optional and does not need to be resolved
    /// unless another package has specified it as a non-optional dependency.
    pub optional: bool,
    /// If set is the OTP application name of the dependency, if not set the
    /// application name is the same as the package name
    pub app: Option<String>,
    /// If set, the repository where the dependency is located
    pub repository: Option<String>,
}

static USER_AGENT: &str = concat!("Gleam v", env!("CARGO_PKG_VERSION"));

// To quote the docs:
//
// > All resources will be signed by the repository's private key.
// > A signed resource is wrapped in a Signed message. The data under
// > the payload field is signed by the signature field.
// >
// > The signature is an (unencoded) RSA signature of the (unencoded)
// > SHA-512 digest of the payload.
//
// https://github.com/hexpm/specifications/blob/master/registry-v2.md#signing
//
fn verify_payload(mut signed: Signed, pem_public_key: &[u8]) -> Result<Vec<u8>, ApiError> {
    let (_, pem) = x509_parser::pem::parse_x509_pem(pem_public_key)
        .map_err(|_| ApiError::IncorrectPayloadSignature)?;
    let (_, spki) = x509_parser::prelude::SubjectPublicKeyInfo::from_der(&pem.contents)
        .map_err(|_| ApiError::IncorrectPayloadSignature)?;
    let payload = std::mem::take(&mut signed.payload);
    let verification = ring::signature::UnparsedPublicKey::new(
        &ring::signature::RSA_PKCS1_2048_8192_SHA512,
        &spki.subject_public_key,
    )
    .verify(payload.as_slice(), signed.signature());

    if verification.is_ok() {
        Ok(payload)
    } else {
        Err(ApiError::IncorrectPayloadSignature)
    }
}
