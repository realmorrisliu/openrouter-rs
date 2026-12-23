use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::transport::RequestContext;
use crate::{
    error::OpenRouterError,
    transport::{request as transport_request, response as transport_response},
    types::{ApiResponse, PaginationOptions},
};

#[derive(Serialize, Deserialize)]
#[non_exhaustive]
pub struct ApiKey {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<ApiKeyTag>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_user: Option<String>,
    pub name: Option<String>,
    pub label: Option<String>,
    pub limit: Option<f64>,
    pub disabled: Option<bool>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub hash: Option<String>,
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
}

crate::utils::debug_public_fields!(ApiKey, name, hash, workspace_id);

#[derive(Serialize, Debug)]
#[non_exhaustive]
pub struct ApiKeyDetails {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub budgets: Vec<KeyBudget>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_budget: Option<KeyBudget>,
    pub label: String,
    pub usage: f64,
    pub is_free_tier: bool,
    pub is_management_key: bool,
    pub rate_limit: RateLimit,
    pub limit: Option<f64>,
    pub limit_remaining: Option<f64>,
    pub allowed_data_regions: Vec<String>,
    pub free_model_daily_requests: Option<FreeModelDailyRequests>,
    pub organization_id: Option<String>,
    pub workspace_id: Option<String>,
    pub limit_reset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_policy: Option<KeyDataPolicy>,
}

/// Per-provider zero data retention requirements effective for an API key.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct KeyDataPolicyZdrRequired {
    pub anthropic: bool,
    pub google: bool,
    pub openai: bool,
    pub other: bool,
    pub xai: bool,
}

/// Effective data policy returned by `GET /key`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct KeyDataPolicy {
    pub free_model_training_disabled: bool,
    pub paid_model_training_disabled: bool,
    pub zdr_required: KeyDataPolicyZdrRequired,
}

/// Budget contributing to the authenticated key's effective spend limit.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct KeyBudget {
    pub scope: String,
    pub guardrail_id: Option<String>,
    pub budget_id: Option<String>,
    pub limit_usd: f64,
    pub spend_usd: f64,
    pub remaining_usd: f64,
    pub reset_interval: Option<String>,
    pub resets_at: Option<String>,
    pub include_byok: bool,
}

#[derive(Serialize, Deserialize, Debug)]
#[non_exhaustive]
pub struct FreeModelDailyRequests {
    pub limit: u32,
    pub remaining: u32,
    pub used: u32,
}

#[derive(Deserialize)]
struct ApiKeyDetailsWire {
    #[serde(default)]
    budgets: Vec<KeyBudget>,
    #[serde(default)]
    effective_budget: Option<KeyBudget>,
    label: String,
    usage: f64,
    is_free_tier: bool,
    #[serde(default)]
    is_management_key: Option<bool>,
    #[serde(default)]
    is_provisioning_key: Option<bool>,
    rate_limit: RateLimit,
    limit: Option<f64>,
    limit_remaining: Option<f64>,
    #[serde(default)]
    allowed_data_regions: Vec<String>,
    #[serde(default)]
    free_model_daily_requests: Option<FreeModelDailyRequests>,
    #[serde(default)]
    organization_id: Option<String>,
    #[serde(default)]
    workspace_id: Option<String>,
    #[serde(default)]
    limit_reset: Option<String>,
    #[serde(default)]
    data_policy: Option<KeyDataPolicy>,
}

impl<'de> Deserialize<'de> for ApiKeyDetails {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = ApiKeyDetailsWire::deserialize(deserializer)?;
        Ok(Self {
            budgets: wire.budgets,
            effective_budget: wire.effective_budget,
            label: wire.label,
            usage: wire.usage,
            is_free_tier: wire.is_free_tier,
            is_management_key: wire
                .is_management_key
                .or(wire.is_provisioning_key)
                .unwrap_or(false),
            rate_limit: wire.rate_limit,
            limit: wire.limit,
            limit_remaining: wire.limit_remaining,
            allowed_data_regions: wire.allowed_data_regions,
            free_model_daily_requests: wire.free_model_daily_requests,
            organization_id: wire.organization_id,
            workspace_id: wire.workspace_id,
            limit_reset: wire.limit_reset,
            data_policy: wire.data_policy,
        })
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[non_exhaustive]
pub struct RateLimit {
    pub requests: f64,
    pub interval: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

fn finite_limit(limit: Option<f64>) -> Result<Option<f64>, &'static str> {
    if limit.is_some_and(|value| !value.is_finite()) {
        return Err("API key spending limit must be finite");
    }
    Ok(limit)
}

pub(crate) fn serialize_limit<S: serde::Serializer>(
    limit: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    finite_limit(*limit)
        .map_err(serde::ser::Error::custom)?
        .serialize(serializer)
}

/// A tag attached to an API key. A tag can have a key without a value.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ApiKeyTag {
    pub key: String,
    pub value: Option<String>,
}

impl ApiKeyTag {
    pub fn new(key: impl Into<String>, value: Option<String>) -> Self {
        Self {
            key: key.into(),
            value,
        }
    }
}

/// API key creation options, including external identity binding.
#[derive(Serialize, Deserialize, Debug, Clone, derive_builder::Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct CreateApiKeyRequest {
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<ApiKeyTag>>,
    #[builder(setter(into))]
    pub name: String,
    #[builder(default, setter(strip_option))]
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_limit"
    )]
    pub limit: Option<f64>,
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    #[builder(default, setter(strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external: Option<ExternalApiKeyIdentity>,
}
impl CreateApiKeyRequest {
    pub fn builder() -> CreateApiKeyRequestBuilder {
        CreateApiKeyRequestBuilder::default()
    }
}
#[derive(Serialize, Deserialize, Clone)]
#[non_exhaustive]
pub struct ExternalApiKeyIdentity {
    pub user: String,
}

crate::utils::debug_public_fields!(ExternalApiKeyIdentity, user);
impl ExternalApiKeyIdentity {
    pub fn new(user: impl Into<String>) -> Self {
        Self { user: user.into() }
    }
}

/// Omitted fields preserve their current values. Use `clear_limit()` to remove a cap.
#[derive(Debug, Clone, Default, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct UpdateApiKeyRequest {
    #[builder(setter(strip_option), default)]
    pub tags: Option<Vec<ApiKeyTag>>,
    #[builder(setter(into, strip_option), default)]
    pub name: Option<String>,
    #[builder(setter(strip_option), default)]
    pub disabled: Option<bool>,
    #[builder(setter(custom), default)]
    pub limit: Option<f64>,
    #[builder(setter(custom), default)]
    clear_limit: bool,
    #[builder(setter(into, strip_option), default)]
    pub workspace_id: Option<String>,
}

crate::utils::deserialize_nullable_patch!(
    UpdateApiKeyRequest,
    {
        name: String,
        disabled: bool,
        workspace_id: String,
        tags: Vec<ApiKeyTag>,
    },
    {
        limit: f64 => clear_limit,
    }
);

impl Serialize for UpdateApiKeyRequest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        if let Some(value) = &self.name {
            map.serialize_entry("name", value)?;
        }
        if let Some(value) = self.disabled {
            map.serialize_entry("disabled", &value)?;
        }
        if let Some(value) = finite_limit(self.limit).map_err(serde::ser::Error::custom)? {
            map.serialize_entry("limit", &value)?;
        } else if self.clear_limit {
            map.serialize_entry("limit", &Option::<f64>::None)?;
        }
        if let Some(value) = &self.workspace_id {
            map.serialize_entry("workspace_id", value)?;
        }
        if let Some(value) = &self.tags {
            map.serialize_entry("tags", value)?;
        }
        map.end()
    }
}

impl UpdateApiKeyRequestBuilder {
    pub fn limit(&mut self, limit: f64) -> &mut Self {
        self.limit = Some(Some(limit));
        self.clear_limit = Some(false);
        self
    }

    /// Remove the spending limit; omitting limit leaves it unchanged.
    pub fn clear_limit(&mut self) -> &mut Self {
        self.limit = Some(None);
        self.clear_limit = Some(true);
        self
    }
}

impl UpdateApiKeyRequest {
    pub fn builder() -> UpdateApiKeyRequestBuilder {
        UpdateApiKeyRequestBuilder::default()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct ListApiKeysParams {
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default)]
    pub offset: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(strip_option), default)]
    pub include_disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(setter(into, strip_option), default)]
    pub workspace_id: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_expired: Option<bool>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_user_id: Option<String>,
}

impl ListApiKeysParams {
    pub fn builder() -> ListApiKeysParamsBuilder {
        ListApiKeysParamsBuilder::default()
    }
}

pub(crate) async fn get_current_api_key_with_client(
    ctx: &RequestContext<'_>,
) -> Result<ApiKeyDetails, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/key");

    let req =
        transport_request::with_bearer_auth(transport_request::get(http_client, &url), api_key);
    let api_response: ApiResponse<_> =
        transport_response::send_json(req, "current API key").await?;
    Ok(api_response.data)
}

pub(crate) async fn list_api_keys_with_client(
    ctx: &RequestContext<'_>,
    pagination: Option<PaginationOptions>,
    include_disabled: Option<bool>,
) -> Result<Vec<ApiKey>, OpenRouterError> {
    list_api_keys_in_workspace_with_client(ctx, pagination, include_disabled, None).await
}

pub(crate) async fn list_api_keys_in_workspace_with_client(
    ctx: &RequestContext<'_>,
    pagination: Option<PaginationOptions>,
    include_disabled: Option<bool>,
    workspace_id: Option<&str>,
) -> Result<Vec<ApiKey>, OpenRouterError> {
    list_api_keys_with_params_with_client(
        ctx,
        &ListApiKeysParams {
            offset: pagination.and_then(|p| p.offset),
            include_disabled,
            workspace_id: workspace_id.map(ToOwned::to_owned),
            include_expired: None,
            creator_user_id: None,
            tag: None,
        },
    )
    .await
}

pub(crate) async fn list_api_keys_with_params_with_client(
    ctx: &RequestContext<'_>,
    query: &ListApiKeysParams,
) -> Result<Vec<ApiKey>, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/keys");
    let req = transport_request::with_bearer_auth(
        transport_request::get(http_client, &url),
        management_key,
    );
    let req = if query.offset.is_none()
        && query.include_disabled.is_none()
        && query.workspace_id.is_none()
        && query.include_expired.is_none()
        && query.creator_user_id.is_none()
        && query.tag.is_none()
    {
        req
    } else {
        req.query(&query)
    };
    let api_response: ApiResponse<_> = transport_response::send_json(req, "API key list").await?;
    Ok(api_response.data)
}

pub(crate) async fn create_api_key_with_client(
    ctx: &RequestContext<'_>,
    name: &str,
    limit: Option<f64>,
) -> Result<ApiKey, OpenRouterError> {
    create_api_key_in_workspace_with_client(ctx, name, limit, None).await
}

pub(crate) async fn create_api_key_in_workspace_with_client(
    ctx: &RequestContext<'_>,
    name: &str,
    limit: Option<f64>,
    workspace_id: Option<&str>,
) -> Result<ApiKey, OpenRouterError> {
    let request = CreateApiKeyRequest {
        name: name.to_string(),
        limit,
        workspace_id: workspace_id.map(ToOwned::to_owned),
        external: None,
        tags: None,
    };
    create_api_key_with_options_with_client(ctx, &request).await
}

pub(crate) async fn create_api_key_with_options_with_client(
    ctx: &RequestContext<'_>,
    request: &CreateApiKeyRequest,
) -> Result<ApiKey, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/keys");

    let response = transport_request::with_bearer_auth(
        transport_request::post(http_client, &url),
        management_key,
    )
    .json(request)
    .send()
    .await?;

    #[derive(Deserialize)]
    struct CreatedKey {
        data: ApiKey,
        key: Option<String>,
    }
    let CreatedKey { mut data, key } =
        transport_response::parse_credential_response(response, "API key creation").await?;
    // Older compatible servers place the one-time secret inside data.
    data.key = Some(
        key.or(data.key)
            .filter(|key| !key.is_empty())
            .ok_or_else(|| {
                OpenRouterError::Unknown(
                    "API key creation response omitted the one-time key".into(),
                )
            })?,
    );
    Ok(data)
}

pub(crate) async fn get_api_key_with_client(
    ctx: &RequestContext<'_>,
    hash: &str,
) -> Result<ApiKey, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!(
        "{base_url}/keys/{}",
        crate::utils::encoded_path_segment(hash)?
    );

    let req = transport_request::with_bearer_auth(
        transport_request::get(http_client, &url),
        management_key,
    );
    let api_response: ApiResponse<_> = transport_response::send_json(req, "API key").await?;
    Ok(api_response.data)
}

pub(crate) async fn delete_api_key_with_client(
    ctx: &RequestContext<'_>,
    hash: &str,
) -> Result<bool, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!(
        "{base_url}/keys/{}",
        crate::utils::encoded_path_segment(hash)?
    );

    transport_response::send_unit(transport_request::with_bearer_auth(
        transport_request::delete(http_client, &url),
        management_key,
    ))
    .await
    .map(|()| true)
}

pub(crate) async fn update_api_key_with_client(
    ctx: &RequestContext<'_>,
    hash: &str,
    name: Option<String>,
    disabled: Option<bool>,
    limit: Option<f64>,
) -> Result<ApiKey, OpenRouterError> {
    let request = UpdateApiKeyRequest {
        name,
        disabled,
        limit,
        ..Default::default()
    };
    update_api_key_with_request(ctx, hash, &request).await
}

pub(crate) async fn update_api_key_with_request(
    ctx: &RequestContext<'_>,
    hash: &str,
    request: &UpdateApiKeyRequest,
) -> Result<ApiKey, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!(
        "{base_url}/keys/{}",
        crate::utils::encoded_path_segment(hash)?
    );
    let req = transport_request::with_bearer_auth(
        transport_request::patch(http_client, &url),
        management_key,
    )
    .json(request);
    let api_response: ApiResponse<_> = transport_response::send_json(req, "API key update").await?;
    Ok(api_response.data)
}
