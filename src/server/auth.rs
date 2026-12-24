//! The routes that sign people in.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::extract::{Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use leptos::logging::error;
use serde::Deserialize;
use tokio::sync::Semaphore;

use super::github::{GitHub, SignInError};
use super::store::{Accounts, SESSION_DAYS};
use super::token::{Cookie, Token};
use crate::api::SignInProblem;

pub const CALLBACK_PATH: &str = "/auth/github/callback";

/// How long somebody may take on GitHub's page. The code lasts as much.
const SIGN_IN_LASTS: Duration = Duration::from_secs(10 * 60);

/// Sign-ins under way at once. Each takes some 200 bytes.
const MAX_PENDING: usize = 4096;

/// Conversations with GitHub at once. Each blocks a thread, and exports need the
/// same few.
static CONVERSATIONS: Semaphore = Semaphore::const_new(2);

pub struct Auth {
    github: GitHub,
    pending: Mutex<HashMap<String, Pending>>,
    secure: bool,
}

/// Stays on the server: the verifier proves to GitHub that whoever trades the
/// code is who started the sign-in.
struct Pending {
    verifier: Token,
    since: Instant,
}

impl Auth {
    pub fn new(github: GitHub, secure: bool) -> Self {
        Self {
            github,
            pending: Mutex::default(),
            secure,
        }
    }

    pub fn is_secure(&self) -> bool {
        self.secure
    }

    fn remember(&self, state: &Token, verifier: Token) {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        if pending.len() >= MAX_PENDING {
            pending.retain(|_, p| p.since.elapsed() < SIGN_IN_LASTS);
        }
        if pending.len() >= MAX_PENDING
            && let Some(oldest) = pending
                .iter()
                .min_by_key(|(_, p)| p.since)
                .map(|(state, _)| state.clone())
        {
            pending.remove(&oldest);
        }
        let since = Instant::now();
        pending.insert(state.as_str().into(), Pending { verifier, since });
    }

    /// Each state works once.
    fn take(&self, state: &Token) -> Option<Token> {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        pending
            .remove(state.as_str())
            .filter(|p| p.since.elapsed() < SIGN_IN_LASTS)
            .map(|p| p.verifier)
    }
}

#[derive(Clone)]
pub struct AuthState {
    pub auth: Arc<Auth>,
    pub accounts: Accounts,
}

/// Sends the browser to GitHub.
pub async fn login(State(AuthState { auth, .. }): State<AuthState>) -> Response {
    let (Ok(state), Ok(verifier)) = (Token::random(), Token::random()) else {
        return back(Some(SignInProblem::Unavailable));
    };
    let url = auth.github.authorize_url(&state, &verifier);
    auth.remember(&state, verifier);
    let lasts = SIGN_IN_LASTS.as_secs() as u32;
    let mut response = redirect(&url);
    response.headers_mut().append(
        header::SET_COOKIE,
        Cookie::SignIn.set(&state, lasts, auth.secure),
    );
    response
}

/// What GitHub adds to the address when it sends the person back.
#[derive(Deserialize)]
pub struct Answer {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// Where GitHub sends the browser back to.
pub async fn callback(
    State(AuthState { auth, accounts }): State<AuthState>,
    Query(answer): Query<Answer>,
    headers: HeaderMap,
) -> Response {
    let result = sign_in(&auth, &accounts, answer, &headers).await;
    let mut response = back(result.as_ref().err().copied());
    let cookies = response.headers_mut();
    cookies.append(header::SET_COOKIE, Cookie::SignIn.clear(auth.secure));
    if let Ok(session) = result {
        let max_age = SESSION_DAYS * 24 * 60 * 60;
        cookies.append(
            header::SET_COOKIE,
            Cookie::Session.set(&session, max_age, auth.secure),
        );
    }
    response
}

async fn sign_in(
    auth: &Arc<Auth>,
    accounts: &Accounts,
    answer: Answer,
    headers: &HeaderMap,
) -> Result<Token, SignInProblem> {
    // The state has to be the one this browser started with. Otherwise a link
    // could sign somebody into an account that is not theirs.
    let state = answer
        .state
        .as_deref()
        .and_then(Token::parse)
        .filter(|state| Cookie::SignIn.read(headers, auth.secure).as_ref() == Some(state))
        .ok_or(SignInProblem::Expired)?;
    let verifier = auth.take(&state).ok_or(SignInProblem::Expired)?;

    if let Some(e) = answer.error {
        if e == "access_denied" {
            return Err(SignInProblem::Cancelled);
        }
        error!("GitHub refused a sign-in: {e:.80?}");
        return Err(SignInProblem::Unavailable);
    }
    let code = answer.code.ok_or(SignInProblem::Expired)?;

    let conversation = {
        let auth = auth.clone();
        async move {
            let _permit = CONVERSATIONS.acquire().await;
            tokio::task::spawn_blocking(move || auth.github.identify(&code, &verifier)).await
        }
    };
    let identity = match tokio::time::timeout(Duration::from_secs(20), conversation).await {
        Ok(Ok(Ok(identity))) => identity,
        Ok(Ok(Err(SignInError::BadCode))) => return Err(SignInProblem::Expired),
        Ok(Ok(Err(SignInError::Unavailable(cause)))) => {
            error!("could not sign in with GitHub: {cause}");
            return Err(SignInProblem::Unavailable);
        }
        Ok(Err(_)) | Err(_) => {
            error!("could not sign in with GitHub: no answer in time");
            return Err(SignInProblem::Unavailable);
        }
    };

    let previous = Cookie::Session.read(headers, auth.secure);
    accounts
        .sign_in(&identity, previous.as_ref())
        .await
        .map_err(|_| SignInProblem::Unavailable)
}

/// Back to the editor, which is the only place a sign-in ever leads to.
fn back(problem: Option<SignInProblem>) -> Response {
    match problem {
        None => redirect("/"),
        Some(problem) => redirect(&format!("/?sign_in={}", problem.slug())),
    }
}

fn redirect(to: &str) -> Response {
    match HeaderValue::from_str(to) {
        Ok(location) => (StatusCode::SEE_OTHER, [(header::LOCATION, location)]).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_works_once_and_memory_is_bounded() {
        let auth = Auth::new(GitHub::fake("http://localhost", String::new()), false);
        let state = Token::random().unwrap();
        auth.remember(&state, Token::random().unwrap());
        assert!(auth.take(&state).is_some());
        assert!(auth.take(&state).is_none());

        for _ in 0..MAX_PENDING + 10 {
            auth.remember(&Token::random().unwrap(), Token::random().unwrap());
        }
        assert_eq!(auth.pending.lock().unwrap().len(), MAX_PENDING);
    }
}
