//! Requests to the routes that are not server functions, with errors the editor can show.

use leptos::prelude::window;
use leptos::server_fn::error::FromServerFnError;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, RequestInit, Response};

use crate::api::ApiError;

pub fn failed(e: JsValue) -> ApiError {
    ApiError::Protocol(format!("{e:?}"))
}

/// Sends `body` and returns the answer, or the error the server answered with.
pub async fn post(
    url: &str,
    body: &JsValue,
    content_type: Option<&str>,
) -> Result<Response, ApiError> {
    let request = RequestInit::new();
    request.set_method("POST");
    request.set_body(body);
    if let Some(content_type) = content_type {
        let headers = Headers::new().map_err(failed)?;
        headers.set("content-type", content_type).map_err(failed)?;
        request.set_headers(&headers);
    }
    let response: Response = JsFuture::from(window().fetch_with_str_and_init(url, &request))
        .await
        .map_err(failed)?
        .unchecked_into();
    if !response.ok() {
        return Err(ApiError::de(text(&response).await?.into()));
    }
    Ok(response)
}

pub async fn text(response: &Response) -> Result<String, ApiError> {
    let body = JsFuture::from(response.text().map_err(failed)?)
        .await
        .map_err(failed)?;
    Ok(body.as_string().unwrap_or_default())
}
