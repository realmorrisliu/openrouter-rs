use std::collections::HashMap;

use derive_builder::Builder;
use serde::{Deserialize, Serialize, Serializer, ser::SerializeMap};
use serde_json::Value;
use urlencoding::encode;

use crate::transport::RequestContext;
use crate::{
    error::OpenRouterError,
    transport::{request as transport_request, response as transport_response},
    types::{ApiResponse, PaginationOptions},
};

#[derive(Serialize)]
struct ListWorkspacesQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
}

/// Workspace-level API key tag policy returned by workspace read endpoints.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WorkspaceApiKeyTagPolicy {
    pub is_tags_required_on_new_keys: bool,
    pub required_tag_keys: Vec<String>,
    pub effective_required_tag_keys: Vec<String>,
    pub is_admin_defined_keys_only: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_guardrail_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_text_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_image_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_provider_sort: Option<String>,
    #[serde(default)]
    pub include_byok_in_budgets: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_logging_api_key_ids: Option<Vec<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_logging_sampling_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_observability_io_logging_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_observability_broadcast_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_data_discount_logging_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled_server_tools: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key_tag_policy: Option<WorkspaceApiKeyTagPolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow_api_key_hash: Option<String>,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct WorkspaceListResponse {
    pub data: Vec<Workspace>,
    pub total_count: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct CreateWorkspaceRequest {
    #[builder(setter(into))]
    pub name: String,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_text_model: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_image_model: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_provider_sort: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_logging_api_key_ids: Option<Vec<u64>>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_logging_sampling_rate: Option<f64>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_data_discount_logging_enabled: Option<bool>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_observability_broadcast_enabled: Option<bool>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_observability_io_logging_enabled: Option<bool>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled_server_tools: Option<Vec<String>>,
}

impl CreateWorkspaceRequest {
    pub fn builder() -> CreateWorkspaceRequestBuilder {
        CreateWorkspaceRequestBuilder::default()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct UpdateWorkspaceRequest {
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_text_model: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_image_model: Option<String>,
    #[builder(setter(into, strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_provider_sort: Option<String>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_logging_api_key_ids: Option<Vec<u64>>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_logging_sampling_rate: Option<f64>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_data_discount_logging_enabled: Option<bool>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_observability_broadcast_enabled: Option<bool>,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_observability_io_logging_enabled: Option<bool>,
    #[builder(setter(custom), default)]
    #[serde(
        default,
        deserialize_with = "crate::utils::deserialize_nullable_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub disabled_server_tools: Option<Option<Vec<String>>>,
    #[builder(setter(strip_option), default)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key_tag_policy: Option<crate::api::organization::ApiKeyTagPolicy>,
    #[builder(setter(custom), default)]
    #[serde(
        default,
        deserialize_with = "crate::utils::deserialize_nullable_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub shadow_api_key_hash: Option<Option<String>>,
}

impl UpdateWorkspaceRequestBuilder {
    pub fn disabled_server_tools<T, S>(&mut self, tools: T) -> &mut Self
    where
        T: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.disabled_server_tools = Some(Some(Some(tools.into_iter().map(Into::into).collect())));
        self
    }

    pub fn clear_disabled_server_tools(&mut self) -> &mut Self {
        self.disabled_server_tools = Some(Some(None));
        self
    }

    pub fn shadow_api_key_hash(&mut self, hash: impl Into<String>) -> &mut Self {
        self.shadow_api_key_hash = Some(Some(Some(hash.into())));
        self
    }

    pub fn clear_shadow_api_key_hash(&mut self) -> &mut Self {
        self.shadow_api_key_hash = Some(Some(None));
        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct UpdateWorkspaceRequestWithClearedIoLoggingApiKeyIds<'a> {
    request: &'a UpdateWorkspaceRequest,
}

impl Serialize for UpdateWorkspaceRequestWithClearedIoLoggingApiKeyIds<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(None)?;
        if let Some(value) = &self.request.name {
            map.serialize_entry("name", value)?;
        }
        if let Some(value) = &self.request.slug {
            map.serialize_entry("slug", value)?;
        }
        if let Some(value) = &self.request.description {
            map.serialize_entry("description", value)?;
        }
        if let Some(value) = &self.request.default_text_model {
            map.serialize_entry("default_text_model", value)?;
        }
        if let Some(value) = &self.request.default_image_model {
            map.serialize_entry("default_image_model", value)?;
        }
        if let Some(value) = &self.request.default_provider_sort {
            map.serialize_entry("default_provider_sort", value)?;
        }
        map.serialize_entry("io_logging_api_key_ids", &Option::<Vec<u64>>::None)?;
        if let Some(value) = &self.request.io_logging_sampling_rate {
            map.serialize_entry("io_logging_sampling_rate", value)?;
        }
        if let Some(value) = &self.request.is_data_discount_logging_enabled {
            map.serialize_entry("is_data_discount_logging_enabled", value)?;
        }
        if let Some(value) = &self.request.is_observability_broadcast_enabled {
            map.serialize_entry("is_observability_broadcast_enabled", value)?;
        }
        if let Some(value) = &self.request.is_observability_io_logging_enabled {
            map.serialize_entry("is_observability_io_logging_enabled", value)?;
        }
        if let Some(value) = &self.request.disabled_server_tools {
            map.serialize_entry("disabled_server_tools", value)?;
        }
        if let Some(value) = &self.request.api_key_tag_policy {
            map.serialize_entry("api_key_tag_policy", value)?;
        }
        if let Some(value) = &self.request.shadow_api_key_hash {
            map.serialize_entry("shadow_api_key_hash", value)?;
        }
        map.end()
    }
}

impl UpdateWorkspaceRequest {
    pub fn builder() -> UpdateWorkspaceRequestBuilder {
        UpdateWorkspaceRequestBuilder::default()
    }

    pub fn with_cleared_io_logging_api_key_ids(
        &self,
    ) -> UpdateWorkspaceRequestWithClearedIoLoggingApiKeyIds<'_> {
        UpdateWorkspaceRequestWithClearedIoLoggingApiKeyIds { request: self }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct DeleteWorkspaceResponse {
    deleted: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct WorkspaceMember {
    pub id: String,
    pub workspace_id: String,
    pub user_id: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ListWorkspaceMembersResponse {
    pub data: Vec<WorkspaceMember>,
    pub total_count: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct WorkspaceMembersRequest {
    pub user_ids: Vec<String>,
}

impl WorkspaceMembersRequest {
    pub fn builder() -> WorkspaceMembersRequestBuilder {
        WorkspaceMembersRequestBuilder::default()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct WorkspaceMembersAddResponse {
    pub added_count: f64,
    pub data: Vec<WorkspaceMember>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct WorkspaceMembersRemoveResponse {
    pub removed_count: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct WorkspaceBudget {
    pub id: String,
    pub workspace_id: String,
    pub limit_usd: f64,
    pub reset_interval: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct ListWorkspaceBudgetsResponse {
    pub data: Vec<WorkspaceBudget>,
    #[serde(default)]
    pub include_byok_in_budgets: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Builder)]
#[builder(build_fn(error = "OpenRouterError"))]
#[non_exhaustive]
pub struct UpsertWorkspaceBudgetRequest {
    pub limit_usd: f64,
    #[builder(setter(strip_option), default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_byok_in_budgets: Option<bool>,
}

impl UpsertWorkspaceBudgetRequest {
    pub fn builder() -> UpsertWorkspaceBudgetRequestBuilder {
        UpsertWorkspaceBudgetRequestBuilder::default()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct UpsertWorkspaceBudgetResponse {
    pub data: WorkspaceBudget,
    #[serde(default)]
    pub include_byok_in_budgets: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[non_exhaustive]
pub struct GetWorkspaceBudgetResponse {
    pub data: WorkspaceBudget,
    #[serde(default)]
    pub include_byok_in_budgets: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct DeleteWorkspaceBudgetResponse {
    deleted: bool,
}

pub(crate) async fn list_workspaces_with_client(
    ctx: &RequestContext<'_>,
    pagination: Option<PaginationOptions>,
) -> Result<WorkspaceListResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces");
    let query = ListWorkspacesQuery {
        offset: pagination.and_then(|p| p.offset),
        limit: pagination.and_then(|p| p.limit),
    };
    let req = transport_request::with_bearer_auth(
        transport_request::get(http_client, &url),
        management_key,
    );
    let req = if query.offset.is_none() && query.limit.is_none() {
        req
    } else {
        req.query(&query)
    };
    transport_response::send_json(req, "workspace list").await
}

pub(crate) async fn create_workspace_with_client(
    ctx: &RequestContext<'_>,
    request: &CreateWorkspaceRequest,
) -> Result<Workspace, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces");
    let req = transport_request::with_bearer_auth(
        transport_request::post(http_client, &url),
        management_key,
    )
    .json(request);
    let payload: ApiResponse<Workspace> =
        transport_response::send_json(req, "workspace creation").await?;
    Ok(payload.data)
}

pub(crate) async fn get_workspace_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
) -> Result<Workspace, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces/{}", encode(id));
    let req = transport_request::with_bearer_auth(
        transport_request::get(http_client, &url),
        management_key,
    );
    let payload: ApiResponse<Workspace> =
        transport_response::send_json(req, "workspace lookup").await?;
    Ok(payload.data)
}

pub(crate) async fn update_workspace_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    request: &UpdateWorkspaceRequest,
) -> Result<Workspace, OpenRouterError> {
    update_workspace_payload_with_client(ctx, id, request).await
}

pub(crate) async fn update_workspace_with_cleared_io_logging_api_key_ids_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    request: &UpdateWorkspaceRequest,
) -> Result<Workspace, OpenRouterError> {
    let request = request.with_cleared_io_logging_api_key_ids();
    update_workspace_payload_with_client(ctx, id, &request).await
}

async fn update_workspace_payload_with_client<T: Serialize + ?Sized>(
    ctx: &RequestContext<'_>,
    id: &str,
    request: &T,
) -> Result<Workspace, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces/{}", encode(id));
    let req = transport_request::with_bearer_auth(
        transport_request::patch(http_client, &url),
        management_key,
    )
    .json(request);
    let payload: ApiResponse<Workspace> =
        transport_response::send_json(req, "workspace update").await?;
    Ok(payload.data)
}

pub(crate) async fn delete_workspace_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    confirm_default_workspace_deletion: Option<bool>,
) -> Result<bool, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces/{}", encode(id));
    let req = transport_request::with_bearer_auth(
        transport_request::delete(http_client, &url),
        management_key,
    );
    let req = match confirm_default_workspace_deletion {
        Some(confirm) => req.query(&[("confirm_default_workspace_deletion", confirm)]),
        None => req,
    };
    let payload: DeleteWorkspaceResponse =
        transport_response::send_json(req, "workspace deletion").await?;
    Ok(payload.deleted)
}

pub(crate) async fn list_workspace_budgets_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
) -> Result<ListWorkspaceBudgetsResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces/{}/budgets", encode(id));
    let req = transport_request::with_bearer_auth(
        transport_request::get(http_client, &url),
        management_key,
    );
    transport_response::send_json(req, "workspace budget list").await
}

pub(crate) async fn get_workspace_budget_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    interval: &str,
) -> Result<GetWorkspaceBudgetResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!(
        "{base_url}/workspaces/{}/budgets/{}",
        encode(id),
        encode(interval)
    );
    let req = transport_request::with_bearer_auth(
        transport_request::get(http_client, &url),
        management_key,
    );
    transport_response::send_json(req, "workspace budget").await
}

pub(crate) async fn upsert_workspace_budget_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    interval: &str,
    request: &UpsertWorkspaceBudgetRequest,
) -> Result<UpsertWorkspaceBudgetResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!(
        "{base_url}/workspaces/{}/budgets/{}",
        encode(id),
        encode(interval)
    );
    let req = transport_request::with_bearer_auth(
        transport_request::put(http_client, &url),
        management_key,
    )
    .json(request);
    transport_response::send_json(req, "workspace budget upsert").await
}

pub(crate) async fn delete_workspace_budget_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    interval: &str,
) -> Result<bool, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!(
        "{base_url}/workspaces/{}/budgets/{}",
        encode(id),
        encode(interval)
    );
    let req = transport_request::with_bearer_auth(
        transport_request::delete(http_client, &url),
        management_key,
    );
    let payload: DeleteWorkspaceBudgetResponse =
        transport_response::send_json(req, "workspace budget deletion").await?;
    Ok(payload.deleted)
}

pub(crate) async fn list_workspace_members_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    pagination: Option<PaginationOptions>,
) -> Result<ListWorkspaceMembersResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces/{}/members", encode(id));
    let query = ListWorkspacesQuery {
        offset: pagination.and_then(|p| p.offset),
        limit: pagination.and_then(|p| p.limit),
    };
    let req = transport_request::with_bearer_auth(
        transport_request::get(http_client, &url),
        management_key,
    );
    let req = if query.offset.is_none() && query.limit.is_none() {
        req
    } else {
        req.query(&query)
    };
    transport_response::send_json(req, "workspace member list").await
}

pub(crate) async fn add_workspace_members_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    request: &WorkspaceMembersRequest,
) -> Result<WorkspaceMembersAddResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces/{}/members/add", encode(id));
    let req = transport_request::with_bearer_auth(
        transport_request::post(http_client, &url),
        management_key,
    )
    .json(request);
    transport_response::send_json(req, "workspace member bulk add").await
}

pub(crate) async fn remove_workspace_members_with_client(
    ctx: &RequestContext<'_>,
    id: &str,
    request: &WorkspaceMembersRequest,
) -> Result<WorkspaceMembersRemoveResponse, OpenRouterError> {
    let RequestContext {
        http_client,
        base_url,
        credential: management_key,
        ..
    } = *ctx;
    let url = format!("{base_url}/workspaces/{}/members/remove", encode(id));
    let req = transport_request::with_bearer_auth(
        transport_request::post(http_client, &url),
        management_key,
    )
    .json(request);
    transport_response::send_json(req, "workspace member bulk removal").await
}
