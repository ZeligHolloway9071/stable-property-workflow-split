use std::{env, time::Duration};

use reqwest::{header::RETRY_AFTER, Client, Method, StatusCode};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use thiserror::Error;

const MAX_ATTEMPTS: u32 = 4;

#[derive(Debug, Error)]
pub enum InfraiError {
    #[error("INFRAI_API_KEY is missing")]
    MissingKey,
    #[error("request transport failed: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("response envelope could not be decoded: {0}")]
    Decode(serde_json::Error),
    #[error("response envelope is missing {0}")]
    MissingEnvelopeField(&'static str),
    #[error("Infrai rejected the request ({status}): {code}: {message}")]
    Api {
        status: u16,
        code: String,
        message: String,
    },
    #[error("Infrai server returned HTTP {0}")]
    Server(u16),
}

#[derive(Debug, Deserialize)]
struct Envelope<T> {
    ok: bool,
    data: Option<T>,
    error: Option<ApiError>,
    #[allow(dead_code)]
    metadata: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct ApiError {
    code: String,
    #[serde(default)]
    message: String,
}

pub struct InfraiClient {
    http: Client,
    key: String,
    base_url: String,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError::MissingKey)?;
        Ok(Self {
            http: Client::new(),
            key,
            base_url: "https://api.infrai.cc".to_owned(),
        })
    }

    pub async fn flag_value<T: DeserializeOwned>(&self, key: &str) -> Result<T, InfraiError> {
        // Infrai capability: flags.get_value
        let path = format!("/v1/flags/get_value/{key}");
        self.get(&path, &[]).await
    }

    pub async fn user<T: DeserializeOwned>(&self, user_id: &str) -> Result<T, InfraiError> {
        let path = format!("/v1/auth/user/get/{user_id}");
        self.get(&path, &[]).await
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, InfraiError> {
        for attempt in 0..MAX_ATTEMPTS {
            let response = self
                .http
                .request(Method::GET, format!("{}{path}", self.base_url))
                .bearer_auth(&self.key)
                .query(query)
                .send()
                .await?;
            let status = response.status();
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse::<u64>().ok());
            let bytes = response.bytes().await?;
            let envelope: Envelope<T> =
                serde_json::from_slice(&bytes).map_err(InfraiError::Decode)?;

            if status == StatusCode::TOO_MANY_REQUESTS && attempt + 1 < MAX_ATTEMPTS {
                let seconds = retry_after.unwrap_or(1_u64 << attempt).min(30);
                tokio::time::sleep(Duration::from_secs(seconds)).await;
                continue;
            }
            if status.is_server_error() {
                return Err(InfraiError::Server(status.as_u16()));
            }
            if !envelope.ok {
                let error = envelope
                    .error
                    .ok_or(InfraiError::MissingEnvelopeField("error"))?;
                return Err(InfraiError::Api {
                    status: status.as_u16(),
                    code: error.code,
                    message: error.message,
                });
            }
            return envelope
                .data
                .ok_or(InfraiError::MissingEnvelopeField("data"));
        }
        unreachable!("retry loop always returns on its final attempt")
    }
}
