use semver::Version;
use serde::Deserialize;
use std::time::Duration;

const RELEASES_API: &str =
    "https://api.github.com/repos/whatever-industries/any-nle/releases?per_page=100";
pub(super) const RELEASES_PAGE: &str = "https://github.com/whatever-industries/any-nle/releases";
const MAX_RESPONSE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

/// An unavailable release feed is equivalent to having no launch notification.
pub(super) fn check() -> Option<Version> {
    let installed = Version::parse(env!("CARGO_PKG_VERSION")).ok()?;
    let config = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_resolve(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(8)))
        .build();
    let agent: ureq::Agent = config.into();
    let mut response = agent
        .get(RELEASES_API)
        .header("User-Agent", "Any-NLE")
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call()
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_RESPONSE_BYTES)
        .read_to_vec()
        .ok()?;
    newer_release(&installed, &bytes)
}

fn newer_release(installed: &Version, bytes: &[u8]) -> Option<Version> {
    let releases: Vec<Release> = serde_json::from_slice(bytes).ok()?;
    releases
        .into_iter()
        .filter(|release| !release.draft)
        .filter_map(|release| {
            let version = Version::parse(release.tag_name.strip_prefix('v')?).ok()?;
            let is_prerelease = release.prerelease || !version.pre.is_empty();
            (!is_prerelease || !installed.pre.is_empty()).then_some(version)
        })
        .filter(|version| version.cmp_precedence(installed).is_gt())
        .max_by(Version::cmp_precedence)
}

pub(super) fn release_url(version: &Version) -> String {
    format!("{RELEASES_PAGE}/tag/v{version}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_installs_find_the_highest_published_version_by_semver() {
        let releases = br#"[
            {"tag_name":"v0.1.0-alpha.9","draft":false,"prerelease":true},
            {"tag_name":"v0.1.0-alpha.12","draft":true,"prerelease":true},
            {"tag_name":"v0.1.0-alpha.11","draft":false,"prerelease":true},
            {"tag_name":"v0.1.0-alpha.10","draft":false,"prerelease":true},
            {"tag_name":"v99.0.0/redirect","draft":false,"prerelease":false}
        ]"#;
        let installed = Version::parse("0.1.0-alpha.9").unwrap();
        let available = newer_release(&installed, releases).unwrap();
        assert_eq!(available, Version::parse("0.1.0-alpha.11").unwrap());
        assert_eq!(
            release_url(&available),
            "https://github.com/whatever-industries/any-nle/releases/tag/v0.1.0-alpha.11"
        );
        assert_eq!(newer_release(&available, releases), None);
        assert_eq!(
            newer_release(&installed, br#"{"message":"API rate limit exceeded"}"#),
            None
        );
    }

    #[test]
    fn alpha_installs_can_update_to_beta_and_then_to_stable() {
        let beta = br#"[
            {"tag_name":"v0.1.0-beta.1","draft":false,"prerelease":true},
            {"tag_name":"v0.1.0-alpha.12","draft":false,"prerelease":true}
        ]"#;
        let installed = Version::parse("0.1.0-alpha.12").unwrap();
        let beta_version = Version::parse("0.1.0-beta.1").unwrap();
        assert_eq!(newer_release(&installed, beta), Some(beta_version.clone()));
        let stable = br#"[
            {"tag_name":"v0.1.0","draft":false,"prerelease":false},
            {"tag_name":"v0.1.0-beta.1","draft":false,"prerelease":true}
        ]"#;
        let stable_version = Version::parse("0.1.0").unwrap();
        assert_eq!(
            newer_release(&beta_version, stable),
            Some(stable_version.clone())
        );
        assert_eq!(newer_release(&installed, stable), Some(stable_version));
    }

    #[test]
    fn stable_installs_ignore_prereleases_and_build_metadata() {
        let releases = br#"[
            {"tag_name":"v2.0.0-alpha.1","draft":false,"prerelease":false},
            {"tag_name":"v1.0.0","draft":false,"prerelease":false},
            {"tag_name":"v2.0.0","draft":false,"prerelease":true},
            {"tag_name":"v1.1.0","draft":true,"prerelease":false}
        ]"#;
        assert_eq!(
            newer_release(&Version::parse("0.9.0").unwrap(), releases),
            Some(Version::parse("1.0.0").unwrap())
        );
        let installed = Version::parse("1.0.0+local").unwrap();
        assert_eq!(newer_release(&installed, releases), None);
    }
}
