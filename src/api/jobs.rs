use crate::{
    error::OpenRouterError,
    transport::{RequestContext, request, response},
};
use serde::{Serialize, de::DeserializeOwned};
use url::Url;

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
    poll(ctx, &url).await
}

fn polling_target(base: &str, target: &str) -> Result<Url, OpenRouterError> {
    let invalid = || OpenRouterError::ConfigError("Invalid or untrusted media polling URL".into());
    let base = Url::parse(base).map_err(|_| invalid())?;
    let url = Url::parse(target).map_err(|_| invalid())?;
    let official = |u: &Url| {
        u.scheme() == "https"
            && u.port().is_none()
            && matches!(
                u.host_str(),
                Some("openrouter.ai" | "eu.openrouter.ai" | "us.openrouter.ai")
            )
    };
    // Custom gateways may only direct their credentials back to their own origin.
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || !(url.origin() == base.origin() || (official(&base) && official(&url)))
    {
        return Err(invalid());
    }
    Ok(url)
}

pub(crate) async fn poll<T: DeserializeOwned>(
    ctx: &RequestContext<'_>,
    target: &str,
) -> Result<T, OpenRouterError> {
    let url = polling_target(ctx.base_url, target)?;
    let req =
        request::with_bearer_auth(request::get(ctx.http_client, url.as_str()), ctx.credential);
    response::send_json(req, "get generation job").await
}

#[cfg(test)]
mod tests {
    use super::polling_target;

    #[test]
    fn only_trusted_regional_hosts_can_receive_job_credentials() {
        let base = "https://openrouter.ai/api/v1";
        let eu = "https://eu.openrouter.ai/api/v1/images/jobs/a%2Fb?region=eu";
        assert_eq!(polling_target(base, eu).unwrap().as_str(), eu);
        assert!(polling_target(eu, "https://us.openrouter.ai/api/v1/images/jobs/id").is_ok());
        assert!(polling_target("https://gateway.example/api/v1", eu).is_err());
        for bad in [
            "http://eu.openrouter.ai/jobs/x",
            "https://eu.openrouter.ai.example/jobs/x",
            "https://openrouter.ai:444/jobs/x",
            "https://user@us.openrouter.ai/jobs/x",
            "/jobs/x",
        ] {
            assert!(polling_target(base, bad).is_err());
        }
    }
}
