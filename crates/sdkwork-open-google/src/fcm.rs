//! Firebase Cloud Messaging endpoint helpers.

/// Firebase Cloud Messaging API origin.
pub const FCM_API_ORIGIN: &str = "https://fcm.googleapis.com";
/// Legacy FCM HTTP send endpoint.
pub const FCM_LEGACY_SEND_URL: &str = "https://fcm.googleapis.com/fcm/send";
/// FCM HTTP v1 projects root.
pub const FCM_V1_PROJECTS_ROOT: &str = "https://fcm.googleapis.com/v1/projects";

/// Builds the FCM HTTP v1 send URL for one project id.
#[must_use]
pub fn v1_send_url(project_id: &str) -> String {
    format!("{FCM_V1_PROJECTS_ROOT}/{project_id}/messages:send")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fcm_endpoints_are_https_and_build_project_urls() {
        assert!(FCM_API_ORIGIN.starts_with("https://"));
        assert!(FCM_LEGACY_SEND_URL.starts_with(FCM_API_ORIGIN));
        assert!(FCM_V1_PROJECTS_ROOT.starts_with(FCM_API_ORIGIN));
        assert_eq!(
            v1_send_url("demo-project"),
            "https://fcm.googleapis.com/v1/projects/demo-project/messages:send"
        );
    }
}
