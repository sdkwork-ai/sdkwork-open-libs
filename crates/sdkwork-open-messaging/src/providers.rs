//! Built-in messaging provider default configurations.
//!
//! These values are the canonical provider presets shared by the admin API and
//! the installation seed contract; consumers reference the constants instead of
//! embedding duplicate endpoint/provider configuration literals.

#![allow(clippy::doc_markdown)]

/// Default configuration for the `enterprise_mail` email provider.
pub const EMAIL_CONFIG_ENTERPRISE_MAIL: &str = r#"{"transport":"smtp","host":"smtp.exmail.qq.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.exmail.qq.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.exmail.qq.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `tencent_exmail` email provider.
pub const EMAIL_CONFIG_TENCENT_EXMAIL: &str = r#"{"transport":"smtp","host":"smtp.exmail.qq.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.exmail.qq.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.exmail.qq.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `aliyun_mail` email provider.
pub const EMAIL_CONFIG_ALIYUN_MAIL: &str = r#"{"transport":"smtp","host":"smtp.qiye.aliyun.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.qiye.aliyun.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop3.qiye.aliyun.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `netease_qiye` email provider.
pub const EMAIL_CONFIG_NETEASE_QIYE: &str = r#"{"transport":"smtp","host":"smtp.qiye.163.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.qiye.163.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.qiye.163.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `mail_263` email provider.
pub const EMAIL_CONFIG_MAIL_263: &str = r#"{"transport":"smtp","host":"smtp.263.net","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.263.net","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.263.net","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `coremail` email provider.
pub const EMAIL_CONFIG_COREMAIL: &str = r#"{"transport":"smtp","host":"smtp.coremail.cn","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.coremail.cn","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.coremail.cn","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `lark_mail` email provider.
pub const EMAIL_CONFIG_LARK_MAIL: &str = r#"{"transport":"smtp","host":"smtp.larksuite.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.larksuite.com","imapPort":"993","imapEncryption":"ssl"}"#;

/// Default configuration for the `exchange_online` email provider.
pub const EMAIL_CONFIG_EXCHANGE_ONLINE: &str = r#"{"transport":"smtp","host":"smtp.office365.com","port":"587","encryption":"starttls","receiveProtocol":"imap","imapHost":"outlook.office365.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"outlook.office365.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `sohu_mail` email provider.
pub const EMAIL_CONFIG_SOHU_MAIL: &str = r#"{"transport":"smtp","host":"smtp.sohu.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.sohu.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.sohu.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `huawei_mail` email provider.
pub const EMAIL_CONFIG_HUAWEI_MAIL: &str = r#"{"transport":"smtp","host":"smtp.sparkspace.huaweicloud.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.sparkspace.huaweicloud.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop3.sparkspace.huaweicloud.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `sina_mail` email provider.
pub const EMAIL_CONFIG_SINA_MAIL: &str = r#"{"transport":"smtp","host":"smtp.sina.net","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.sina.net","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop3.sina.net","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `exchange_cn` email provider.
pub const EMAIL_CONFIG_EXCHANGE_CN: &str = r#"{"transport":"smtp","host":"smtp.partner.outlook.cn","port":"587","encryption":"starttls","receiveProtocol":"imap","imapHost":"partner.outlook.cn","imapPort":"993","imapEncryption":"ssl","pop3Host":"partner.outlook.cn","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `google_workspace` email provider.
pub const EMAIL_CONFIG_GOOGLE_WORKSPACE: &str = r#"{"transport":"smtp","host":"smtp.gmail.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.gmail.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.gmail.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `tencent_mail` email provider.
pub const EMAIL_CONFIG_TENCENT_MAIL: &str = r#"{"transport":"smtp","host":"smtp.qq.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.qq.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.qq.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `mail_139` email provider.
pub const EMAIL_CONFIG_MAIL_139: &str = r#"{"transport":"smtp","host":"smtp.139.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.139.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.139.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `gmail` email provider.
pub const EMAIL_CONFIG_GMAIL: &str = r#"{"transport":"smtp","host":"smtp.gmail.com","port":"465","encryption":"ssl","receiveProtocol":"imap","imapHost":"imap.gmail.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"pop.gmail.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `microsoft` email provider.
pub const EMAIL_CONFIG_MICROSOFT: &str = r#"{"transport":"smtp","host":"smtp.office365.com","port":"587","encryption":"starttls","receiveProtocol":"imap","imapHost":"outlook.office365.com","imapPort":"993","imapEncryption":"ssl","pop3Host":"outlook.office365.com","pop3Port":"995","pop3Encryption":"ssl"}"#;

/// Default configuration for the `aliyun` email provider.
pub const EMAIL_CONFIG_ALIYUN: &str = r#"{"transport":"smtp","host":"smtpdm.aliyun.com","port":"465","encryption":"ssl","receiveProtocol":"none"}"#;

/// Default configuration for the `tencent` email provider.
pub const EMAIL_CONFIG_TENCENT: &str = r#"{"transport":"smtp","host":"smtp.qcloudmail.com","port":"465","encryption":"ssl","receiveProtocol":"none"}"#;

/// Default configuration for the `amazon_ses` email provider.
pub const EMAIL_CONFIG_AMAZON_SES: &str = r#"{"transport":"smtp","host":"email-smtp.us-east-1.amazonaws.com","port":"465","encryption":"ssl","region":"us-east-1","receiveProtocol":"none"}"#;

/// Default configuration for the `sendgrid` email provider.
pub const EMAIL_CONFIG_SENDGRID: &str =
    r#"{"transport":"http_api","apiBaseUrl":"https://api.sendgrid.com","receiveProtocol":"none"}"#;

/// Default configuration for the `mailgun` email provider.
pub const EMAIL_CONFIG_MAILGUN: &str = r#"{"transport":"http_api","apiBaseUrl":"https://api.mailgun.net","region":"us","receiveProtocol":"none"}"#;

/// Default configuration for the `postmark` email provider.
pub const EMAIL_CONFIG_POSTMARK: &str = r#"{"transport":"http_api","apiBaseUrl":"https://api.postmarkapp.com","receiveProtocol":"none"}"#;

/// Default configuration for the `resend` email provider.
pub const EMAIL_CONFIG_RESEND: &str =
    r#"{"transport":"http_api","apiBaseUrl":"https://api.resend.com","receiveProtocol":"none"}"#;

/// Default configuration for the `smtp` email provider.
pub const EMAIL_CONFIG_SMTP: &str =
    r#"{"transport":"smtp","host":"","port":"465","encryption":"ssl","receiveProtocol":"none"}"#;

/// Default configuration for the `tencent` SMS provider.
pub const SMS_CONFIG_TENCENT: &str =
    r#"{"region":"ap-guangzhou","endpoint":"https://sms.tencentcloudapi.com"}"#;

/// Default configuration for the `aliyun` SMS provider.
pub const SMS_CONFIG_ALIYUN: &str =
    r#"{"region":"cn-hangzhou","endpoint":"https://dysmsapi.aliyuncs.com"}"#;

/// Default configuration for the `huawei` SMS provider.
pub const SMS_CONFIG_HUAWEI: &str =
    r#"{"region":"cn-north-4","endpoint":"https://smsapi.cn-north-4.myhuaweicloud.com"}"#;

/// Default configuration for the `yuntongxun` SMS provider.
pub const SMS_CONFIG_YUNTONGXUN: &str = r#"{"endpoint":"https://app.cloopen.com:8883"}"#;

/// Default configuration for the `submail` SMS provider.
pub const SMS_CONFIG_SUBMAIL: &str = r#"{"endpoint":"https://api-v4.mysubmail.com"}"#;

/// Default configuration for the `chuanglan` SMS provider.
pub const SMS_CONFIG_CHUANGLAN: &str = r#"{"endpoint":"https://smssh1.253.com"}"#;

/// Default configuration for the `twilio` SMS provider.
pub const SMS_CONFIG_TWILIO: &str = r#"{"apiBaseUrl":"https://api.twilio.com"}"#;

/// Default configuration for the `generic_http` SMS provider.
pub const SMS_CONFIG_GENERIC_HTTP: &str = r#"{}"#;

/// Email provider default configurations in delivery priority order.
pub const EMAIL_PROVIDER_CONFIGS: &[(&str, &str)] = &[
    ("enterprise_mail", EMAIL_CONFIG_ENTERPRISE_MAIL),
    ("tencent_exmail", EMAIL_CONFIG_TENCENT_EXMAIL),
    ("aliyun_mail", EMAIL_CONFIG_ALIYUN_MAIL),
    ("netease_qiye", EMAIL_CONFIG_NETEASE_QIYE),
    ("mail_263", EMAIL_CONFIG_MAIL_263),
    ("coremail", EMAIL_CONFIG_COREMAIL),
    ("lark_mail", EMAIL_CONFIG_LARK_MAIL),
    ("exchange_online", EMAIL_CONFIG_EXCHANGE_ONLINE),
    ("sohu_mail", EMAIL_CONFIG_SOHU_MAIL),
    ("huawei_mail", EMAIL_CONFIG_HUAWEI_MAIL),
    ("sina_mail", EMAIL_CONFIG_SINA_MAIL),
    ("exchange_cn", EMAIL_CONFIG_EXCHANGE_CN),
    ("google_workspace", EMAIL_CONFIG_GOOGLE_WORKSPACE),
    ("tencent_mail", EMAIL_CONFIG_TENCENT_MAIL),
    ("mail_139", EMAIL_CONFIG_MAIL_139),
    ("gmail", EMAIL_CONFIG_GMAIL),
    ("microsoft", EMAIL_CONFIG_MICROSOFT),
    ("aliyun", EMAIL_CONFIG_ALIYUN),
    ("tencent", EMAIL_CONFIG_TENCENT),
    ("amazon_ses", EMAIL_CONFIG_AMAZON_SES),
    ("sendgrid", EMAIL_CONFIG_SENDGRID),
    ("mailgun", EMAIL_CONFIG_MAILGUN),
    ("postmark", EMAIL_CONFIG_POSTMARK),
    ("resend", EMAIL_CONFIG_RESEND),
    ("smtp", EMAIL_CONFIG_SMTP),
];

/// SMS provider default configurations in delivery priority order.
pub const SMS_PROVIDER_CONFIGS: &[(&str, &str)] = &[
    ("tencent", SMS_CONFIG_TENCENT),
    ("aliyun", SMS_CONFIG_ALIYUN),
    ("huawei", SMS_CONFIG_HUAWEI),
    ("yuntongxun", SMS_CONFIG_YUNTONGXUN),
    ("submail", SMS_CONFIG_SUBMAIL),
    ("chuanglan", SMS_CONFIG_CHUANGLAN),
    ("twilio", SMS_CONFIG_TWILIO),
    ("generic_http", SMS_CONFIG_GENERIC_HTTP),
];

/// Finds one email provider default configuration by provider key.
#[must_use]
pub fn email_provider_config(provider: &str) -> Option<&'static str> {
    EMAIL_PROVIDER_CONFIGS
        .iter()
        .find_map(|(key, value)| (*key == provider).then_some(*value))
}

/// Finds one SMS provider default configuration by provider key.
#[must_use]
pub fn sms_provider_config(provider: &str) -> Option<&'static str> {
    SMS_PROVIDER_CONFIGS
        .iter()
        .find_map(|(key, value)| (*key == provider).then_some(*value))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn every_provider_default_is_a_json_object() {
        assert_eq!(EMAIL_PROVIDER_CONFIGS.len(), 25);
        assert_eq!(SMS_PROVIDER_CONFIGS.len(), 8);
        for (provider, config) in EMAIL_PROVIDER_CONFIGS.iter().chain(SMS_PROVIDER_CONFIGS) {
            let value: serde_json::Value = serde_json::from_str(config).expect("json");
            assert!(value.is_object(), "{provider} config must be an object");
        }
    }
}
