use crate::{
    error::OpenRouterError,
    transport::{RequestContext, request, response},
};
use serde::{Serialize, de::DeserializeOwned};

pub(crate) async fn submit<T: DeserializeOwned>(
    ctx: &RequestContext<'_>,
    path: &str,
    body: &impl Serialize,
) -> Result<T, OpenRouterError> {
    let req = request::with_client_request_headers(
        request::post(ctx.http_client, &format!("{}/{path}", ctx.base_url)),
        ctx.credential,
        ctx.x_title,
        ctx.http_referer,
        ctx.app_categories,
    )?
    .json(body);
    response::send_json(req, "submit generation job").await
}

pub(crate) async fn get<T: DeserializeOwned>(
    ctx: &RequestContext<'_>,
    path: &str,
    id: &str,
) -> Result<T, OpenRouterError> {
    let url = format!(
        "{}/{path}/{}",
        ctx.base_url,
        crate::utils::encoded_path_segment(id)?
    );
    let req = request::with_bearer_auth(request::get(ctx.http_client, &url), ctx.credential);
    response::send_json(req, "get generation job").await
}
