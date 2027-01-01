//! Social profile display metadata shared by consumer admin UIs.
//!
//! These values are presentation defaults (example placeholders and shipped
//! footer links), not API endpoints. Keeping them here prevents every consumer
//! frontend and backend default from drifting into its own host literals.

/// X (Twitter) profile origin.
pub const X_PROFILE_BASE_URL: &str = "https://x.com";
/// Facebook profile origin.
pub const FACEBOOK_PROFILE_BASE_URL: &str = "https://www.facebook.com";
/// X (Twitter) API origin.
pub const X_API_ORIGIN: &str = "https://api.x.com";
/// Douyin open-platform API origin.
pub const DOUYIN_OPEN_API_ORIGIN: &str = "https://open.douyin.com";

/// Display defaults for one social platform link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocialPlatformDefault {
    /// Stable platform code used by consumer contracts.
    pub code: &'static str,
    /// Example URL shown in admin link inputs.
    pub url_placeholder: &'static str,
    /// Whether a fresh deployment enables the link by default.
    pub default_enabled: bool,
    /// Default URL shipped by a fresh deployment.
    pub default_url: &'static str,
}

/// Shipped display defaults for every social platform.
pub const SOCIAL_PLATFORM_DEFAULTS: &[SocialPlatformDefault] = &[
    SocialPlatformDefault {
        code: "github",
        url_placeholder: "https://github.com/your-org",
        default_enabled: true,
        default_url: "https://github.com/sdkwork-ai",
    },
    SocialPlatformDefault {
        code: "twitter",
        url_placeholder: "https://x.com/your-handle",
        default_enabled: true,
        default_url: "https://twitter.com",
    },
    SocialPlatformDefault {
        code: "linkedin",
        url_placeholder: "https://www.linkedin.com/company/your-org",
        default_enabled: true,
        default_url: "https://linkedin.com",
    },
    SocialPlatformDefault {
        code: "youtube",
        url_placeholder: "https://www.youtube.com/@your-channel",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "weibo",
        url_placeholder: "https://weibo.com/your-account",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "xiaohongshu",
        url_placeholder: "https://www.xiaohongshu.com/user/profile/your-id",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "bilibili",
        url_placeholder: "https://space.bilibili.com/your-id",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "douyin",
        url_placeholder: "https://www.douyin.com/user/your-id",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "zhihu",
        url_placeholder: "https://www.zhihu.com/people/your-id",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "telegram",
        url_placeholder: "https://t.me/your-channel",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "discord",
        url_placeholder: "https://discord.gg/your-invite",
        default_enabled: false,
        default_url: "",
    },
    SocialPlatformDefault {
        code: "email",
        url_placeholder: "mailto:contact@example.com",
        default_enabled: true,
        default_url: "mailto:contact@sdkwork.com",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn social_defaults_have_unique_codes_and_non_empty_placeholders() {
        let mut codes = BTreeSet::new();
        for platform in SOCIAL_PLATFORM_DEFAULTS {
            assert!(!platform.code.is_empty());
            assert!(
                codes.insert(platform.code),
                "duplicate code {}",
                platform.code
            );
            assert!(!platform.url_placeholder.is_empty());
        }
    }

    #[test]
    fn enabled_social_defaults_ship_a_link() {
        for platform in SOCIAL_PLATFORM_DEFAULTS {
            if platform.default_enabled {
                assert!(
                    !platform.default_url.is_empty(),
                    "enabled platform {} needs a default URL",
                    platform.code
                );
            }
        }
    }
}
