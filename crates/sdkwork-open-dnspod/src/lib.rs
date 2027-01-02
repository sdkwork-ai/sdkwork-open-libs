//! DNSPod API protocol metadata and response parsing helpers.
//!
//! HTTP transport and credential storage stay with the consuming service.

#![warn(missing_docs)]

pub mod dnspod;

pub use dnspod::{
    ACTION_DOMAIN_INFO, ACTION_RECORD_CREATE, ACTION_RECORD_LIST, ACTION_RECORD_MODIFY,
    ACTION_RECORD_REMOVE, ACTION_RECORD_STATUS, DNSPOD_CHALLENGE_TTL_SECONDS,
    DNSPOD_DEFAULT_BASE_URL, DNSPOD_DEFAULT_LINE_ID, DNSPOD_DEFAULT_TTL, DNSPOD_ERROR_LANGUAGE,
    DNSPOD_ERROR_LANGUAGE_PARAMETER, DNSPOD_RECORD_INVENTORY_LIMIT, DNSPOD_RECORD_PAGE_ROWS,
    DNSPOD_SUCCESS_CODE, DnspodListRecord, DnspodNumber, DnspodRecord, DnspodResponse,
    DnspodStatus, common_request_fields, endpoint, login_token,
};
