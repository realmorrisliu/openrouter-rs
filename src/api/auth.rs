use crate::transport::HttpClient;
use derive_builder::Builder;
use serde::{Deserialize, Serialize};

use crate::transport::RequestContext;
use crate::{
    error::OpenRouterError,
    transport::{request as transport_request, response as transport_response},
    types::ApiResponse,
};

#[derive(Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthRequest {
    code: String,
    code_verifier: Option<String>,
    code_challenge_method: Option<CodeChallengeMethod>,
}

crate::utils::debug_public_fields!(AuthRequest, code_challenge_method);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum CodeChallengeMethod {
    #[serde(rename = "S256")]
    S256,
    Plain,
}

#[derive(Serialize, Deserialize)]
#[non_exhaustive]
pub struct AuthResponse {
    pub key: String,
    pub user_id: Option<String>,
}

crate::utils::debug_public_fields!(AuthResponse, user_id);

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum UsageLimitType {
    Daily,
    Weekly,
    Monthly,
}

/// Request payload for `POST /auth/keys/code`.
#[derive(Serialize, Deserialize, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct CreateAuthCodeRequest {
    #[builder(setter(into))]
    callback_url: String,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    code_challenge: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    code_challenge_method: Option<CodeChallengeMethod>,
    #[builder(setter(strip_option), default)]
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "crate::api::api_keys::serialize_limit"
    )]
    limit: Option<f64>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    expires_at: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    key_label: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    usage_limit_type: Option<UsageLimitType>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    workspace_id: Option<String>,
}

crate::utils::debug_public_fields!(CreateAuthCodeRequest, usage_limit_type);

impl CreateAuthCodeRequest {
    pub fn builder() -> CreateAuthCodeRequestBuilder {
        CreateAuthCodeRequestBuilder::default()
    }
}

/// Response payload for `POST /auth/keys/code`.
#[derive(Serialize, Deserialize, Clone)]
#[non_exhaustive]
pub struct AuthCodeData {
    pub id: String,
    pub app_id: f64,
    pub created_at: String,
}

crate::utils::debug_public_fields!(AuthCodeData, app_id);

pub(crate) async fn exchange_code_for_api_key_with_client(
    ctx: &RequestContext<'_>,
    code_verifier: Option<&str>,
    code_challenge_method: Option<CodeChallengeMethod>,
) -> Result<AuthResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: code,
        ..
    } = *ctx;
    let url = format!("{base_url}/auth/keys");
    let request = AuthRequest {
        code: code.to_string(),
        code_verifier: code_verifier.map(|s| s.to_string()),
        code_challenge_method,
    };

    let response = transport_request::post(http_client, &url)
        .json(&request)
        .send()
        .await?;

    transport_response::parse_credential_response(response, "auth key exchange").await
}

pub(crate) async fn create_auth_code_with_client(
    ctx: &RequestContext<'_>,
    request: &CreateAuthCodeRequest,
) -> Result<AuthCodeData, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: api_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/auth/keys/code");
    let response =
        transport_request::with_bearer_auth(transport_request::post(http_client, &url), api_key)
            .json(request)
            .send()
            .await?;

    let payload: ApiResponse<AuthCodeData> =
        transport_response::parse_credential_response(response, "auth code creation").await?;
    Ok(payload.data)
}

/// RFC 8693 workload identity token exchange request.
#[derive(Serialize, Deserialize, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct OAuthTokenExchangeRequest {
    #[builder(setter(into), default)]
    #[serde(skip_serializing_if = "String::is_empty")]
    pub federation_policy_id: String,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
    #[builder(setter(into))]
    /// Compact three-part JWT validated by the workload federation policy.
    pub subject_token: String,
    #[builder(
        default = "String::from(\"urn:ietf:params:oauth:grant-type:token-exchange\")",
        setter(into)
    )]
    pub grant_type: String,
    #[builder(
        default = "String::from(\"urn:ietf:params:oauth:token-type:jwt\")",
        setter(into)
    )]
    pub subject_token_type: String,
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_token_type: Option<String>,
    #[builder(default, setter(into, strip_option))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
}

crate::utils::debug_public_fields!(OAuthTokenExchangeRequest, grant_type);

impl OAuthTokenExchangeRequest {
    pub fn builder() -> OAuthTokenExchangeRequestBuilder {
        OAuthTokenExchangeRequestBuilder::default()
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[non_exhaustive]
pub struct OAuthTokenResponse {
    pub access_token: String,
    pub expires_in: u64,
    pub issued_token_type: String,
    pub scope: String,
    pub token_type: String,
}

crate::utils::debug_public_fields!(OAuthTokenResponse, expires_in, token_type);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct OAuthJwk {
    pub alg: String,
    pub crv: String,
    pub kid: String,
    pub kty: String,
    #[serde(rename = "use")]
    pub key_use: String,
    pub x: String,
    pub y: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct OAuthJwksResponse {
    pub keys: Vec<OAuthJwk>,
}

pub(crate) async fn get_oauth_jwks_with_client(
    http_client: &HttpClient,
    base_url: &str,
) -> Result<OAuthJwksResponse, OpenRouterError> {
    let req = transport_request::get(http_client, &format!("{base_url}/oauth/jwks"));
    transport_response::send_json(req, "OAuth signing keys").await
}

pub(crate) async fn exchange_oauth_token_with_client(
    ctx: &RequestContext<'_>,
    request: &OAuthTokenExchangeRequest,
) -> Result<OAuthTokenResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        ..
    } = *ctx;
    let response = transport_request::post(http_client, &format!("{base_url}/oauth/token"))
        .form(request)
        .send()
        .await?;
    transport_response::parse_credential_response(response, "OAuth token exchange").await
}
