pub(crate) fn is_newer(latest: &str, current: &str) -> Option<bool> {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => Some(l > c),
        _ => None,
    }
}

pub(crate) fn extract_version_from_latest_tag(latest_tag_name: &str) -> anyhow::Result<String> {
    latest_tag_name
        .strip_prefix("rust-v")
        .map(str::to_owned)
        .ok_or_else(|| anyhow::anyhow!("Failed to parse latest tag name '{latest_tag_name}'"))
}

pub(crate) fn is_source_build_version(version: &str) -> bool {
    parse_version(version) == Some((0, 0, 0))
}

fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let mut iter = v.trim().split('.');
    let maj = iter.next()?.parse::<u64>().ok()?;
    let min = iter.next()?.parse::<u64>().ok()?;
    let pat = iter.next()?.parse::<u64>().ok()?;
    Some((maj, min, pat))
}

/// GitHub repository (`owner/name`) hosting `ailiance_coder` releases.
pub(crate) const DEFAULT_RELEASE_REPO: &str = "ailiance/ailiance-coder";

/// Returns the GitHub REST API base URL.
///
/// Defaults to `https://api.github.com`; overridable through the
/// `AILIANCE_CODER_GITHUB_API` environment variable so tests can point the
/// release check at a local mock server.
pub(crate) fn github_api_base() -> String {
    std::env::var("AILIANCE_CODER_GITHUB_API")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "https://api.github.com".to_string())
}

/// Builds the GitHub "latest release" endpoint for `repo` under `api_base`.
pub(crate) fn latest_release_url(api_base: &str, repo: &str) -> String {
    format!(
        "{}/repos/{repo}/releases/latest",
        api_base.trim_end_matches('/')
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn extracts_version_from_latest_tag() {
        assert_eq!(
            extract_version_from_latest_tag("rust-v1.5.0").expect("failed to parse version"),
            "1.5.0"
        );
    }

    #[test]
    fn latest_tag_without_prefix_is_invalid() {
        assert!(extract_version_from_latest_tag("v1.5.0").is_err());
    }

    #[test]
    fn prerelease_version_is_not_considered_newer() {
        assert_eq!(is_newer("0.11.0-beta.1", "0.11.0"), None);
        assert_eq!(is_newer("1.0.0-rc.1", "1.0.0"), None);
    }

    #[test]
    fn plain_semver_comparisons_work() {
        assert_eq!(is_newer("0.11.1", "0.11.0"), Some(true));
        assert_eq!(is_newer("0.11.0", "0.11.1"), Some(false));
        assert_eq!(is_newer("1.0.0", "0.9.9"), Some(true));
        assert_eq!(is_newer("0.9.9", "1.0.0"), Some(false));
    }

    #[test]
    fn source_build_version_is_not_checked() {
        assert!(is_source_build_version("0.0.0"));
        assert!(!is_source_build_version("0.1.0"));
    }

    #[test]
    fn whitespace_is_ignored() {
        assert_eq!(parse_version(" 1.2.3 \n"), Some((1, 2, 3)));
        assert_eq!(is_newer(" 1.2.3 ", "1.2.2"), Some(true));
    }

    #[test]
    fn latest_release_url_targets_ailiance_repo() {
        let url = latest_release_url("https://api.github.com", DEFAULT_RELEASE_REPO);
        assert_eq!(
            url,
            "https://api.github.com/repos/ailiance/ailiance-coder/releases/latest"
        );
        assert!(!url.contains("openai"), "legacy openai repo in {url}");
    }

    #[test]
    fn latest_release_url_honors_injected_base() {
        let url = latest_release_url("http://127.0.0.1:8080/", DEFAULT_RELEASE_REPO);
        assert_eq!(
            url,
            "http://127.0.0.1:8080/repos/ailiance/ailiance-coder/releases/latest"
        );
    }

    #[test]
    fn github_api_base_defaults_to_public_api() {
        // The override env var is read by github_api_base(); when it is unset the
        // public GitHub API is used. Guarded so a set env var doesn't fail the run.
        if std::env::var_os("AILIANCE_CODER_GITHUB_API").is_none() {
            assert_eq!(github_api_base(), "https://api.github.com");
        }
    }
}
