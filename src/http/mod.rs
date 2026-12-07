use crate::error::GoogleApiError;
use crate::SearchConsoleApi;
use reqwest::header::{ACCEPT, CONTENT_LENGTH};
use reqwest::{Method, RequestBuilder};
use serde::de::DeserializeOwned;
use serde::Serialize;

impl SearchConsoleApi {
    /// Sends a GET (no request body) and reads the JSON response.
    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        url: &str,
        token: &str,
    ) -> Result<T, GoogleApiError> {
        parse(fetch(self.request(Method::GET, url, token)).await?)
    }

    /// Sends a POST with a JSON body and reads the JSON response.
    pub(crate) async fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        url: &str,
        token: &str,
        body: &B,
    ) -> Result<T, GoogleApiError> {
        parse(fetch(self.request(Method::POST, url, token).json(body)).await?)
    }

    /// Sends a PUT or DELETE without a request body, for operations whose
    /// response has no body either.
    pub(crate) async fn send_without_body(
        &self,
        method: Method,
        url: &str,
        token: &str,
    ) -> Result<(), GoogleApiError> {
        // Google can answer 411 Length Required to a PUT without Content-Length,
        // and the HTTP client leaves it out when there is no body.
        let put = method == Method::PUT;
        let request = self.request(method, url, token);
        let request = if put {
            request.header(CONTENT_LENGTH, 0)
        } else {
            request
        };
        fetch(request).await?;
        Ok(())
    }

    fn request(&self, method: Method, url: &str, token: &str) -> RequestBuilder {
        let request = self
            .client
            .request(method, url)
            .header(ACCEPT, "application/json")
            .bearer_auth(token);
        match self.timeout {
            Some(timeout) => request.timeout(timeout),
            None => request,
        }
    }
}

/// Sends the request and returns the body of a 2xx response.
async fn fetch(request: RequestBuilder) -> Result<String, GoogleApiError> {
    let response = request
        .send()
        .await
        .map_err(|e| GoogleApiError::Connection(e.to_string()))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|e| GoogleApiError::Connection(e.to_string()))?;
    if !status.is_success() {
        return Err(GoogleApiError::Api {
            status: status.as_u16(),
            message: text,
        });
    }
    Ok(text)
}

fn parse<T: DeserializeOwned>(text: String) -> Result<T, GoogleApiError> {
    serde_json::from_str(&text).map_err(|_| GoogleApiError::JsonParse(text))
}
