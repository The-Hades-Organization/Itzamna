pub mod account;
pub mod documents;
mod error;

pub use account::SignInProblem;
pub use error::ApiError;

#[cfg(feature = "ssr")]
mod request {
    use leptos::prelude::*;

    use super::ApiError;
    use crate::server::Access;

    /// Who is asking, as decided by the middleware in `server::guard`.
    ///
    /// A request that did not go through it is refused, never treated as shared.
    pub fn access() -> Result<Access, ApiError> {
        use_context::<axum::http::request::Parts>()
            .and_then(|parts| parts.extensions.get::<Access>().cloned())
            .ok_or_else(|| fail(ApiError::internal("request without access information")))
    }

    /// Gives the response the status of the error, which would otherwise be 500.
    pub fn fail(error: ApiError) -> ApiError {
        if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
            response.set_status(error.status());
        }
        error
    }
}
