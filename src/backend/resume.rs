use dioxus::prelude::*;

pub const RESUME_URL: &str = "/resume.pdf";

#[cfg(all(feature = "server", debug_assertions))]
const RESUME_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/resume.pdf");

#[cfg(all(feature = "server", not(debug_assertions)))]
const RESUME_PATH: &str = "./resume.pdf";

#[server]
pub async fn resume_available() -> Result<bool, ServerFnError> {
    Ok(tokio::fs::metadata(RESUME_PATH)
        .await
        .is_ok_and(|metadata| metadata.is_file())
        && tokio::fs::File::open(RESUME_PATH).await.is_ok())
}

#[cfg(feature = "server")]
pub fn resume_download() -> dioxus::server::axum::routing::MethodRouter {
    use dioxus::server::axum::{
        http::{HeaderValue, header},
        response::Response,
        routing::get_service,
    };
    use tower_http::{services::ServeFile, set_header::SetResponseHeaderLayer};

    get_service(ServeFile::new(RESUME_PATH))
        .route_layer(SetResponseHeaderLayer::overriding(
            header::CONTENT_DISPOSITION,
            |response: &Response| {
                response.status().is_success().then(|| {
                    HeaderValue::from_static("attachment; filename=\"Rui-Jiang-Resume.pdf\"")
                })
            },
        ))
        .route_layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}
