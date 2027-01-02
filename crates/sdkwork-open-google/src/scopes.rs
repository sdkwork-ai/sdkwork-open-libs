//! Google OAuth scope constants.

/// Google OAuth scope for Firebase Cloud Messaging.
pub const GOOGLE_FIREBASE_MESSAGING_SCOPE: &str =
    "https://www.googleapis.com/auth/firebase.messaging";
/// Google OAuth scope for YouTube uploads.
pub const GOOGLE_YOUTUBE_UPLOAD_SCOPE: &str = "https://www.googleapis.com/auth/youtube.upload";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_scopes_are_https_auth_scopes() {
        for scope in [GOOGLE_FIREBASE_MESSAGING_SCOPE, GOOGLE_YOUTUBE_UPLOAD_SCOPE] {
            assert!(scope.starts_with("https://www.googleapis.com/auth/"));
        }
    }
}
