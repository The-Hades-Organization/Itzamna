//! Downloads the exported project, with errors the editor can show.

use pb_model::Document;

use crate::api::ApiError;

/// Sends `doc` to be exported and hands the zip to the browser as a download.
///
/// A plain link would fail silently, or save the error as the file.
#[cfg(feature = "hydrate")]
pub async fn download_project(doc: &Document, hosting: bool) -> Result<(), ApiError> {
    use leptos::prelude::{document, set_timeout, window};
    use leptos::server_fn::error::FromServerFnError;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Blob, Headers, HtmlAnchorElement, RequestInit, Response, Url};

    let failed = |e: JsValue| ApiError::Protocol(format!("{e:?}"));

    let json = serde_json::to_string(doc).map_err(|e| ApiError::Protocol(e.to_string()))?;
    let headers = Headers::new().map_err(failed)?;
    headers
        .set("content-type", "application/json")
        .map_err(failed)?;
    let request = RequestInit::new();
    request.set_method("POST");
    request.set_headers(&headers);
    request.set_body(&json.into());
    let url = format!("/export?hosting={}", u8::from(hosting));
    let response: Response = JsFuture::from(window().fetch_with_str_and_init(&url, &request))
        .await
        .map_err(failed)?
        .unchecked_into();
    if !response.ok() {
        let body = JsFuture::from(response.text().map_err(failed)?)
            .await
            .map_err(failed)?;
        return Err(ApiError::de(body.as_string().unwrap_or_default().into()));
    }
    let name = response
        .headers()
        .get("content-disposition")
        .ok()
        .flatten()
        .and_then(|value| {
            let (_, name) = value.split_once("filename=\"")?;
            Some(name.split_once('"')?.0.to_string())
        })
        .unwrap_or_default();
    let blob: Blob = JsFuture::from(response.blob().map_err(failed)?)
        .await
        .map_err(failed)?
        .unchecked_into();

    let object = Url::create_object_url_with_blob(&blob).map_err(failed)?;
    let link: HtmlAnchorElement = document()
        .create_element("a")
        .map_err(failed)?
        .unchecked_into();
    link.set_href(&object);
    link.set_download(&name);
    link.click();
    // Revoking right away can cancel the download in some browsers.
    set_timeout(
        move || {
            let _ = Url::revoke_object_url(&object);
        },
        std::time::Duration::from_secs(60),
    );
    Ok(())
}

/// Only runs in answer to a click, which the server never gets.
#[cfg(not(feature = "hydrate"))]
pub async fn download_project(_doc: &Document, _hosting: bool) -> Result<(), ApiError> {
    Ok(())
}
