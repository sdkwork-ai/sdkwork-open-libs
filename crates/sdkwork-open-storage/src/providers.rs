//! Cloud object-storage provider metadata and S3 compatibility defaults.

/// Metadata for one built-in S3-compatible cloud object-storage provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageProviderDescriptor {
    /// Stable provider kind key.
    pub provider_kind: &'static str,
    /// Default regional endpoint URL used when bootstrapping a provider row.
    pub endpoint_url: &'static str,
    /// Default region written with the provider row.
    pub default_region: &'static str,
    /// Region fallback used when constructing an S3 client with no explicit region.
    pub s3_default_region: &'static str,
    /// Console page where an operator creates access keys.
    pub console_url: &'static str,
    /// Vendor label for the public access-key half.
    pub access_key_label: &'static str,
    /// Vendor label for the secret access-key half.
    pub secret_key_label: &'static str,
    /// Vendor environment variable suggested for the public access-key half.
    pub default_env_access_key: &'static str,
    /// Vendor environment variable suggested for the secret access-key half.
    pub default_env_secret_key: &'static str,
    /// Whether the vendor expects bucket-in-path addressing by default.
    pub force_path_style: bool,
    /// Whether the vendor allows dots in bucket names.
    pub bucket_name_allows_dots: bool,
    /// Maximum accepted `PutBucketCors` XML payload size, when capped.
    pub bucket_cors_max_payload_bytes: Option<usize>,
    /// Account-level service endpoint when it differs from the regional endpoint.
    pub service_endpoint: Option<&'static str>,
}

/// S3 XML namespace used by bucket CORS and related API payloads.
pub const S3_XML_NAMESPACE: &str = "http://s3.amazonaws.com/doc/2006-03-01/";

/// Metadata for the `s3_compatible` object-storage provider.
pub const S3_COMPATIBLE: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "s3_compatible",
    endpoint_url: "https://s3.us-east-1.amazonaws.com",
    default_region: "us-east-1",
    s3_default_region: "us-east-1",
    console_url: "https://console.aws.amazon.com/iam/home#/security_credentials",
    access_key_label: "Access Key ID",
    secret_key_label: "Secret Access Key",
    default_env_access_key: "AWS_ACCESS_KEY_ID",
    default_env_secret_key: "AWS_SECRET_ACCESS_KEY",
    force_path_style: false,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `aliyun_oss` object-storage provider.
pub const ALIYUN_OSS: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "aliyun_oss",
    endpoint_url: "https://oss-cn-hangzhou.aliyuncs.com",
    default_region: "cn-hangzhou",
    s3_default_region: "us-east-1",
    console_url: "https://ram.console.aliyun.com/manage/ak",
    access_key_label: "AccessKey ID",
    secret_key_label: "AccessKey Secret",
    default_env_access_key: "ALIBABA_CLOUD_ACCESS_KEY_ID",
    default_env_secret_key: "ALIBABA_CLOUD_ACCESS_KEY_SECRET",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `tencent_cos` object-storage provider.
pub const TENCENT_COS: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "tencent_cos",
    endpoint_url: "https://cos.ap-guangzhou.myqcloud.com",
    default_region: "ap-guangzhou",
    s3_default_region: "us-east-1",
    console_url: "https://console.cloud.tencent.com/cam/capi",
    access_key_label: "SecretId",
    secret_key_label: "SecretKey",
    default_env_access_key: "COS_SECRET_ID",
    default_env_secret_key: "COS_SECRET_KEY",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: Some(65536),
    service_endpoint: Some("https://service.cos.myqcloud.com"),
};

/// Metadata for the `huawei_obs` object-storage provider.
pub const HUAWEI_OBS: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "huawei_obs",
    endpoint_url: "https://obs.cn-north-1.myhuaweicloud.com",
    default_region: "cn-north-1",
    s3_default_region: "us-east-1",
    console_url: "https://console.huaweicloud.com/iam/#/myCredential",
    access_key_label: "Access Key ID (AK)",
    secret_key_label: "Secret Access Key (SK)",
    default_env_access_key: "HUAWEI_ACCESS_KEY_ID",
    default_env_secret_key: "HUAWEI_SECRET_ACCESS_KEY",
    force_path_style: false,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: Some(65536),
    service_endpoint: None,
};

/// Metadata for the `volcengine_tos` object-storage provider.
pub const VOLCENGINE_TOS: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "volcengine_tos",
    endpoint_url: "https://tos-cn-beijing.volces.com",
    default_region: "cn-beijing",
    s3_default_region: "us-east-1",
    console_url: "https://console.volcengine.com/iam/keymanage/",
    access_key_label: "Access Key ID (AK)",
    secret_key_label: "Secret Access Key (SK)",
    default_env_access_key: "VOLC_ACCESSKEY",
    default_env_secret_key: "VOLC_SECRETKEY",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: Some(20480),
    service_endpoint: None,
};

/// Metadata for the `google_cloud_storage` object-storage provider.
pub const GOOGLE_CLOUD_STORAGE: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "google_cloud_storage",
    endpoint_url: "https://storage.googleapis.com",
    default_region: "us-central1",
    s3_default_region: "us-east-1",
    console_url: "https://console.cloud.google.com/storage/settings;tab=interoperability",
    access_key_label: "HMAC Access ID",
    secret_key_label: "HMAC Secret",
    default_env_access_key: "GOOGLE_ACCESS_KEY_ID",
    default_env_secret_key: "GOOGLE_SECRET_ACCESS_KEY",
    force_path_style: false,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `baidu_bos` object-storage provider.
pub const BAIDU_BOS: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "baidu_bos",
    endpoint_url: "https://s3.bj.bcebos.com",
    default_region: "bj",
    s3_default_region: "us-east-1",
    console_url: "https://console.bce.baidu.com/iam/#/iam/accesslist",
    access_key_label: "Access Key ID (AK)",
    secret_key_label: "Secret Access Key (SK)",
    default_env_access_key: "BCE_ACCESS_KEY_ID",
    default_env_secret_key: "BCE_SECRET_ACCESS_KEY",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: Some(20480),
    service_endpoint: None,
};

/// Metadata for the `kingsoft_ks3` object-storage provider.
pub const KINGSOFT_KS3: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "kingsoft_ks3",
    endpoint_url: "https://ks3-cn-beijing.ksyuncs.com",
    default_region: "BEIJING",
    s3_default_region: "us-east-1",
    console_url: "https://console.ksyun.com/#/accessKey/list",
    access_key_label: "Access Key ID",
    secret_key_label: "Secret Access Key",
    default_env_access_key: "KS3_ACCESS_KEY_ID",
    default_env_secret_key: "KS3_SECRET_ACCESS_KEY",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `qiniu_kodo` object-storage provider.
pub const QINIU_KODO: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "qiniu_kodo",
    endpoint_url: "https://s3-cn-east-1.qiniucs.com",
    default_region: "cn-east-1",
    s3_default_region: "us-east-1",
    console_url: "https://portal.qiniu.com/user/key",
    access_key_label: "AccessKey",
    secret_key_label: "SecretKey",
    default_env_access_key: "QINIU_ACCESS_KEY",
    default_env_secret_key: "QINIU_SECRET_KEY",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `china_mobile_ecloud` object-storage provider.
pub const CHINA_MOBILE_ECLOUD: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "china_mobile_ecloud",
    endpoint_url: "https://eos-wuxi-1.cmecloud.cn",
    default_region: "wuxi-1",
    s3_default_region: "us-east-1",
    console_url: "https://ecloud.10086.cn/",
    access_key_label: "Access Key (AK)",
    secret_key_label: "Secret Key (SK)",
    default_env_access_key: "ECLOUD_ACCESS_KEY",
    default_env_secret_key: "ECLOUD_SECRET_KEY",
    force_path_style: true,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `china_telecom_eos` object-storage provider.
pub const CHINA_TELECOM_EOS: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "china_telecom_eos",
    endpoint_url: "https://ooscn-shanghai.ctyunapi.cn",
    default_region: "shanghai",
    s3_default_region: "us-east-1",
    console_url: "https://www.ctyun.cn/console/user/aksk",
    access_key_label: "Access Key (AK)",
    secret_key_label: "Secret Key (SK)",
    default_env_access_key: "CTYUN_ACCESS_KEY",
    default_env_secret_key: "CTYUN_SECRET_KEY",
    force_path_style: true,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `china_unicom_wo` object-storage provider.
pub const CHINA_UNICOM_WO: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "china_unicom_wo",
    endpoint_url: "https://oss-cn-hangzhou.wocloud.com",
    default_region: "hangzhou",
    s3_default_region: "us-east-1",
    console_url: "https://www.wocloud.com.cn/",
    access_key_label: "Access Key (AK)",
    secret_key_label: "Secret Key (SK)",
    default_env_access_key: "WO_ACCESS_KEY",
    default_env_secret_key: "WO_SECRET_KEY",
    force_path_style: true,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `minio` object-storage provider.
pub const MINIO: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "minio",
    endpoint_url: "https://minio.internal.sdkwork.local",
    default_region: "us-east-1",
    s3_default_region: "us-east-1",
    console_url: "https://min.io/docs/minio/linux/administration/identity-access-management/minio-user-management.html",
    access_key_label: "Access Key",
    secret_key_label: "Secret Key",
    default_env_access_key: "MINIO_ROOT_USER",
    default_env_secret_key: "MINIO_ROOT_PASSWORD",
    force_path_style: true,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `cloudflare_r2` object-storage provider.
pub const CLOUDFLARE_R2: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "cloudflare_r2",
    endpoint_url: "https://placeholder.r2.cloudflarestorage.com",
    default_region: "auto",
    s3_default_region: "auto",
    console_url: "https://dash.cloudflare.com/?to=/:account/r2/api-tokens",
    access_key_label: "Access Key ID",
    secret_key_label: "Secret Access Key",
    default_env_access_key: "R2_ACCESS_KEY_ID",
    default_env_secret_key: "R2_SECRET_ACCESS_KEY",
    force_path_style: true,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `backblaze_b2` object-storage provider.
pub const BACKBLAZE_B2: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "backblaze_b2",
    endpoint_url: "https://s3.us-west-004.backblazeb2.com",
    default_region: "us-west-004",
    s3_default_region: "us-east-1",
    console_url: "https://secure.backblaze.com/app_keys.htm",
    access_key_label: "Application Key ID",
    secret_key_label: "Application Key",
    default_env_access_key: "B2_APPLICATION_KEY_ID",
    default_env_secret_key: "B2_APPLICATION_KEY",
    force_path_style: false,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `wasabi` object-storage provider.
pub const WASABI: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "wasabi",
    endpoint_url: "https://s3.us-east-1.wasabisys.com",
    default_region: "us-east-1",
    s3_default_region: "us-east-1",
    console_url: "https://console.wasabisys.com/#/access_keys",
    access_key_label: "Access Key",
    secret_key_label: "Secret Key",
    default_env_access_key: "WASABI_ACCESS_KEY",
    default_env_secret_key: "WASABI_SECRET_KEY",
    force_path_style: false,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `digitalocean_spaces` object-storage provider.
pub const DIGITALOCEAN_SPACES: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "digitalocean_spaces",
    endpoint_url: "https://nyc3.digitaloceanspaces.com",
    default_region: "nyc3",
    s3_default_region: "us-east-1",
    console_url: "https://cloud.digitalocean.com/account/api/tokens",
    access_key_label: "Access Key",
    secret_key_label: "Secret Key",
    default_env_access_key: "SPACES_ACCESS_KEY_ID",
    default_env_secret_key: "SPACES_SECRET_ACCESS_KEY",
    force_path_style: false,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `linode_object_storage` object-storage provider.
pub const LINODE_OBJECT_STORAGE: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "linode_object_storage",
    endpoint_url: "https://us-east-1.linodeobjects.com",
    default_region: "us-east-1",
    s3_default_region: "us-east-1",
    console_url: "https://cloud.linode.com/object-storage/access-keys",
    access_key_label: "Access Key",
    secret_key_label: "Secret Key",
    default_env_access_key: "LINODE_ACCESS_KEY",
    default_env_secret_key: "LINODE_SECRET_KEY",
    force_path_style: true,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `vultr_object_storage` object-storage provider.
pub const VULTR_OBJECT_STORAGE: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "vultr_object_storage",
    endpoint_url: "https://ewr1.vultrobjects.com",
    default_region: "ewr1",
    s3_default_region: "us-east-1",
    console_url: "https://my.vultr.com/objectstorage/",
    access_key_label: "Access Key",
    secret_key_label: "Secret Key",
    default_env_access_key: "VULTR_ACCESS_KEY",
    default_env_secret_key: "VULTR_SECRET_KEY",
    force_path_style: true,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `scaleway_object_storage` object-storage provider.
pub const SCALEWAY_OBJECT_STORAGE: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "scaleway_object_storage",
    endpoint_url: "https://s3.fr-par.scw.cloud",
    default_region: "fr-par",
    s3_default_region: "us-east-1",
    console_url: "https://console.scaleway.com/iam/api-keys",
    access_key_label: "Access Key",
    secret_key_label: "Secret Key",
    default_env_access_key: "SCW_ACCESS_KEY",
    default_env_secret_key: "SCW_SECRET_KEY",
    force_path_style: false,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `oracle_cloud_storage` object-storage provider.
pub const ORACLE_CLOUD_STORAGE: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "oracle_cloud_storage",
    endpoint_url: "https://placeholder.oraclecloud.com",
    default_region: "us-ashburn-1",
    s3_default_region: "us-east-1",
    console_url: "https://cloud.oracle.com/identity/domains/my-profile/api-keys",
    access_key_label: "Access Key",
    secret_key_label: "Secret Key",
    default_env_access_key: "OCI_ACCESS_KEY",
    default_env_secret_key: "OCI_SECRET_KEY",
    force_path_style: true,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `ibm_cos` object-storage provider.
pub const IBM_COS: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "ibm_cos",
    endpoint_url: "https://s3.us-east.cloud-object-storage.appdomain.cloud",
    default_region: "us-east",
    s3_default_region: "us-east-1",
    console_url: "https://cloud.ibm.com/iam/apikeys",
    access_key_label: "Access Key ID",
    secret_key_label: "Secret Access Key",
    default_env_access_key: "IBM_COS_ACCESS_KEY_ID",
    default_env_secret_key: "IBM_COS_SECRET_ACCESS_KEY",
    force_path_style: true,
    bucket_name_allows_dots: true,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `alibaba_cloud_international` object-storage provider.
pub const ALIBABA_CLOUD_INTERNATIONAL: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "alibaba_cloud_international",
    endpoint_url: "https://oss-ap-southeast-1.aliyuncs.com",
    default_region: "ap-southeast-1",
    s3_default_region: "us-east-1",
    console_url: "https://account.alibabacloud.com/",
    access_key_label: "AccessKey ID",
    secret_key_label: "AccessKey Secret",
    default_env_access_key: "ALIBABA_CLOUD_ACCESS_KEY_ID",
    default_env_secret_key: "ALIBABA_CLOUD_ACCESS_KEY_SECRET",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: None,
    service_endpoint: None,
};

/// Metadata for the `tencent_cloud_international` object-storage provider.
pub const TENCENT_CLOUD_INTERNATIONAL: StorageProviderDescriptor = StorageProviderDescriptor {
    provider_kind: "tencent_cloud_international",
    endpoint_url: "https://cos.ap-singapore.myqcloud.com",
    default_region: "ap-singapore",
    s3_default_region: "us-east-1",
    console_url: "https://console.intl.cloud.tencent.com/cam/capi",
    access_key_label: "SecretId",
    secret_key_label: "SecretKey",
    default_env_access_key: "COS_SECRET_ID",
    default_env_secret_key: "COS_SECRET_KEY",
    force_path_style: false,
    bucket_name_allows_dots: false,
    bucket_cors_max_payload_bytes: Some(65536),
    service_endpoint: Some("https://service.cos.myqcloud.com"),
};

/// All built-in S3-compatible cloud object-storage provider descriptors.
pub const STORAGE_PROVIDERS: &[StorageProviderDescriptor] = &[
    S3_COMPATIBLE,
    ALIYUN_OSS,
    TENCENT_COS,
    HUAWEI_OBS,
    VOLCENGINE_TOS,
    GOOGLE_CLOUD_STORAGE,
    BAIDU_BOS,
    KINGSOFT_KS3,
    QINIU_KODO,
    CHINA_MOBILE_ECLOUD,
    CHINA_TELECOM_EOS,
    CHINA_UNICOM_WO,
    MINIO,
    CLOUDFLARE_R2,
    BACKBLAZE_B2,
    WASABI,
    DIGITALOCEAN_SPACES,
    LINODE_OBJECT_STORAGE,
    VULTR_OBJECT_STORAGE,
    SCALEWAY_OBJECT_STORAGE,
    ORACLE_CLOUD_STORAGE,
    IBM_COS,
    ALIBABA_CLOUD_INTERNATIONAL,
    TENCENT_CLOUD_INTERNATIONAL,
];

/// Regional endpoint URLs that differ from a provider's default bootstrap endpoint.
///
/// Each entry is `(provider_kind, region, endpoint_url)`.
pub const STORAGE_REGIONAL_ENDPOINTS: &[(&str, &str, &str)] = &[
    (
        "aliyun_oss",
        "cn-hongkong",
        "https://oss-cn-hongkong.aliyuncs.com",
    ),
    (
        "tencent_cos",
        "ap-hongkong",
        "https://cos.ap-hongkong.myqcloud.com",
    ),
];

/// Finds built-in object-storage provider metadata by kind key.
#[must_use]
pub fn provider(kind: &str) -> Option<&'static StorageProviderDescriptor> {
    STORAGE_PROVIDERS
        .iter()
        .find(|entry| entry.provider_kind == kind)
}

/// Canonicalizes an operator-supplied storage provider key or alias.
///
/// Returns the canonical vendor key shared with [`provider_kind_from_endpoint`]
/// (`aws_s3`, `aliyun_oss`, `alibaba_cloud_international`, `tencent_cos`,
/// `tencent_cloud_international`, ..., `generic_s3_compatible`), or `None` when
/// the key is not recognized.
#[must_use]
pub fn canonical_provider_kind(raw: &str) -> Option<&'static str> {
    let normalized = raw.trim().to_ascii_lowercase();
    let canonical = match normalized.as_str() {
        "aws" | "aws_s3" | "amazon_s3" => "aws_s3",
        "minio" => "minio",
        "r2" | "cloudflare" | "cloudflare_r2" => "cloudflare_r2",
        "oss" | "aliyun" | "aliyun_oss" | "alibaba_oss" => "aliyun_oss",
        "aliyun_intl"
        | "aliyun_international"
        | "alibaba_cloud_international"
        | "alibabacloud_intl" => "alibaba_cloud_international",
        "cos" | "tencent" | "tencent_cos" => "tencent_cos",
        "tencent_intl" | "tencent_international" | "tencent_cloud_international" | "cos_intl" => {
            "tencent_cloud_international"
        }
        "obs" | "huawei" | "huawei_obs" => "huawei_obs",
        "tos" | "volc" | "volcengine" | "volcengine_tos" | "volcano" | "volcano_tos"
        | "bytedance_tos" => "volcengine_tos",
        "bos" | "baidu" | "baidu_bos" => "baidu_bos",
        "ks3" | "kingsoft" | "kingsoft_ks3" | "ksyun" => "kingsoft_ks3",
        "kodo" | "qiniu" | "qiniu_kodo" => "qiniu_kodo",
        "ecloud" | "china_mobile" | "china_mobile_ecloud" | "cmecloud" | "cmss" => {
            "china_mobile_ecloud"
        }
        "eos" | "china_telecom" | "china_telecom_eos" | "ctyun" | "ctyun_eos" => {
            "china_telecom_eos"
        }
        "unicom_wo" | "china_unicom" | "china_unicom_wo" | "wocloud" | "wo" => "china_unicom_wo",
        "gcs" | "google_cloud_storage" | "google_storage" => "google_cloud_storage",
        "b2" | "backblaze" | "backblaze_b2" => "backblaze_b2",
        "wasabi" => "wasabi",
        "spaces" | "digitalocean" | "digitalocean_spaces" | "do_spaces" => "digitalocean_spaces",
        "linode" | "linode_object_storage" | "akamai" => "linode_object_storage",
        "vultr" | "vultr_object_storage" => "vultr_object_storage",
        "scaleway" | "scaleway_object_storage" | "scw" => "scaleway_object_storage",
        "oci" | "oracle" | "oracle_cloud_storage" => "oracle_cloud_storage",
        "ibm" | "ibm_cos" | "cos_ibm" => "ibm_cos",
        "generic_s3" | "generic_s3_compatible" => "generic_s3_compatible",
        _ => return None,
    };
    Some(canonical)
}

/// Classifies an operator-supplied S3 endpoint by its vendor host.
///
/// Returns the canonical vendor key used by storage configuration
/// (`aws_s3`, `aliyun_oss`, `alibaba_cloud_international`, `tencent_cos`,
/// `tencent_cloud_international`, ...), or `None` when the endpoint is not a
/// recognized vendor host. Mainland and international endpoints of the same
/// vendor are distinguished where their host/region spelling differs.
#[must_use]
pub fn provider_kind_from_endpoint(raw: &str) -> Option<&'static str> {
    let normalized = raw.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    // Cloudflare R2's account-scoped host is `<account>.r2.cloudflarestorage.com`;
    // the bare `r2.dev` public host is not a storage endpoint.
    if normalized.contains(".r2.cloudflarestorage.com") {
        return Some("cloudflare_r2");
    }
    // Alibaba's mainland (`oss-cn-*`) and international (`oss-*-intl`) hosts share
    // the domain; the region spelling selects the descriptor.
    if normalized.contains("aliyuncs.com") {
        if normalized.contains("-intl") {
            return Some("alibaba_cloud_international");
        }
        return Some("aliyun_oss");
    }
    if normalized.contains(".myqcloud.com") || normalized.contains(".cos.tencentcos") {
        // International COS hosts carry `intl` in the region segment.
        if normalized.contains("intl") || normalized.contains("cos-intl") {
            return Some("tencent_cloud_international");
        }
        return Some("tencent_cos");
    }
    if normalized.contains(".myhuaweicloud.com") {
        return Some("huawei_obs");
    }
    if normalized.contains(".volces.com") || normalized.contains("volcengine") {
        return Some("volcengine_tos");
    }
    if normalized.contains("bcebos.com") {
        return Some("baidu_bos");
    }
    if normalized.contains("ks3-cn") || normalized.contains("ksyuncs.com") {
        return Some("kingsoft_ks3");
    }
    if normalized.contains("qiniucs.com") || normalized.contains("kodo") {
        return Some("qiniu_kodo");
    }
    if normalized.contains("cmecloud.cn") {
        return Some("china_mobile_ecloud");
    }
    // China Telecom's real endpoint is `ooscn-<region>.ctyunapi.cn` (hyphen).
    if normalized.contains("ctyun.cn") || normalized.contains("ctyunapi.cn") {
        return Some("china_telecom_eos");
    }
    if normalized.contains("wocloud.com") || normalized.contains("wos.com.cn") {
        return Some("china_unicom_wo");
    }
    if normalized.contains("storage.googleapis.com") {
        return Some("google_cloud_storage");
    }
    if normalized.contains("backblazeb2.com") {
        return Some("backblaze_b2");
    }
    if normalized.contains("wasabisys.com") {
        return Some("wasabi");
    }
    if normalized.contains("digitaloceanspaces.com") {
        return Some("digitalocean_spaces");
    }
    if normalized.contains("linodeobjects.com") {
        return Some("linode_object_storage");
    }
    if normalized.contains("vultrobjects.com") {
        return Some("vultr_object_storage");
    }
    if normalized.contains("scw.cloud") {
        return Some("scaleway_object_storage");
    }
    if normalized.contains("oraclecloud.com") {
        return Some("oracle_cloud_storage");
    }
    if normalized.contains("cloud-object-storage") || normalized.contains(".ibm.com") {
        return Some("ibm_cos");
    }
    // AWS endpoints use the `aws_s3` profile key (metadata is `S3_COMPATIBLE`).
    if normalized.contains("amazonaws.com") {
        return Some("aws_s3");
    }
    if normalized.contains("minio") || normalized.contains("127.0.0.1:9000") {
        return Some("minio");
    }
    None
}

/// Builds the vendor regional S3-compatible endpoint for providers whose host
/// embeds the region.
///
/// Supports Tencent COS (mainland and international) and Aliyun OSS (mainland
/// and international). Returns `None` for other providers or an empty region.
#[must_use]
pub fn regional_endpoint(provider_kind: &str, region: &str) -> Option<String> {
    let region = region.trim();
    if region.is_empty() {
        return None;
    }
    match provider_kind {
        "tencent_cos" | "tencent_cloud_international" => {
            Some(format!("https://cos.{region}.myqcloud.com"))
        }
        "aliyun_oss" | "alibaba_cloud_international" => {
            Some(format!("https://oss-{region}.aliyuncs.com"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]
    use super::*;

    #[test]
    fn regional_endpoint_builds_supported_vendor_hosts() {
        assert_eq!(
            regional_endpoint("tencent_cos", "ap-guangzhou").as_deref(),
            Some("https://cos.ap-guangzhou.myqcloud.com")
        );
        assert_eq!(
            regional_endpoint("tencent_cloud_international", "ap-singapore").as_deref(),
            Some("https://cos.ap-singapore.myqcloud.com")
        );
        assert_eq!(
            regional_endpoint("aliyun_oss", "cn-shanghai").as_deref(),
            Some("https://oss-cn-shanghai.aliyuncs.com")
        );
        assert_eq!(
            regional_endpoint("alibaba_cloud_international", "ap-southeast-1").as_deref(),
            Some("https://oss-ap-southeast-1.aliyuncs.com")
        );
    }

    #[test]
    fn regional_endpoint_rejects_unknown_vendor_or_empty_region() {
        assert!(regional_endpoint("s3_compatible", "us-east-1").is_none());
        assert!(regional_endpoint("tencent_cos", "   ").is_none());
    }

    #[test]
    fn regional_endpoint_matches_published_regional_table() {
        for &(provider_kind, region, endpoint) in STORAGE_REGIONAL_ENDPOINTS {
            assert_eq!(
                regional_endpoint(provider_kind, region).as_deref(),
                Some(endpoint)
            );
        }
    }

    #[test]
    fn canonical_provider_kind_normalizes_vendor_aliases() {
        assert_eq!(canonical_provider_kind("cloudflare"), Some("cloudflare_r2"));
        assert_eq!(
            canonical_provider_kind("aliyun_intl"),
            Some("alibaba_cloud_international")
        );
        assert_eq!(
            canonical_provider_kind("  COS_INTL "),
            Some("tencent_cloud_international")
        );
        assert_eq!(
            canonical_provider_kind("bytedance_tos"),
            Some("volcengine_tos")
        );
        assert_eq!(
            canonical_provider_kind("do_spaces"),
            Some("digitalocean_spaces")
        );
        assert_eq!(
            canonical_provider_kind("generic_s3"),
            Some("generic_s3_compatible")
        );
        assert_eq!(canonical_provider_kind("aws"), Some("aws_s3"));
    }

    #[test]
    fn canonical_provider_kind_rejects_unknown_keys() {
        assert!(canonical_provider_kind("").is_none());
        assert!(canonical_provider_kind("not-a-storage-vendor").is_none());
        assert!(canonical_provider_kind("s3_compatible").is_none());
    }

    #[test]
    fn every_provider_has_unique_kind_and_tls_metadata() {
        let mut kinds = std::collections::BTreeSet::new();
        for entry in STORAGE_PROVIDERS {
            assert!(kinds.insert(entry.provider_kind));
            assert!(entry.endpoint_url.starts_with("https://"));
            assert!(entry.console_url.starts_with("https://"));
            assert!(!entry.default_region.is_empty());
            assert!(!entry.access_key_label.trim().is_empty());
            assert!(!entry.secret_key_label.trim().is_empty());
            assert_ne!(entry.access_key_label, entry.secret_key_label);
            assert!(
                entry
                    .default_env_access_key
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            );
            assert!(
                entry
                    .default_env_secret_key
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            );
            assert_eq!(provider(entry.provider_kind), Some(entry));
        }
        assert_eq!(STORAGE_PROVIDERS.len(), 24);
    }

    #[test]
    fn regional_endpoints_reference_known_providers_over_tls() {
        let mut seen = std::collections::BTreeSet::new();
        for (kind, region, endpoint) in STORAGE_REGIONAL_ENDPOINTS {
            assert!(provider(kind).is_some(), "unknown provider kind: {kind}");
            assert!(!region.is_empty());
            assert!(endpoint.starts_with("https://"));
            assert!(seen.insert((*kind, *region)));
        }
    }

    #[test]
    fn classifies_vendor_endpoints_from_hosts() {
        assert_eq!(
            provider_kind_from_endpoint("https://s3.us-east-1.amazonaws.com"),
            Some("aws_s3")
        );
        assert_eq!(
            provider_kind_from_endpoint("https://oss-cn-hangzhou.aliyuncs.com"),
            Some("aliyun_oss")
        );
        assert_eq!(
            provider_kind_from_endpoint("https://oss-ap-southeast-1-intl.aliyuncs.com"),
            Some("alibaba_cloud_international")
        );
        assert_eq!(
            provider_kind_from_endpoint("https://cos.ap-guangzhou.myqcloud.com"),
            Some("tencent_cos")
        );
        assert_eq!(
            provider_kind_from_endpoint("https://cos.ap-singapore-intl.myqcloud.com"),
            Some("tencent_cloud_international")
        );
        assert_eq!(
            provider_kind_from_endpoint("https://ooscn-shanghai.ctyunapi.cn"),
            Some("china_telecom_eos")
        );
        assert_eq!(
            provider_kind_from_endpoint("https://acct.r2.cloudflarestorage.com"),
            Some("cloudflare_r2")
        );
        assert_eq!(
            provider_kind_from_endpoint("http://127.0.0.1:9000"),
            Some("minio")
        );
        assert_eq!(provider_kind_from_endpoint("  "), None);
        assert_eq!(
            provider_kind_from_endpoint("https://storage.example.com"),
            None
        );
    }
}
