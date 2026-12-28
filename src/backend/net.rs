//! Общий HTTP-клиент с таймаутами и повтором при сбоях сети.

use std::time::Duration;

use serde::de::DeserializeOwned;

const USER_AGENT: &str = concat!("Tessera/", env!("CARGO_PKG_VERSION"));
const ATTEMPTS: u32 = 3;

pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

/// Ошибка, после которой есть смысл попробовать ещё раз.
fn temporary(error: &reqwest::Error) -> bool {
    error
        .status()
        .is_none_or(|s| s.is_server_error() || s.as_u16() == 429)
}

/// Выполняет запрос и читает тело целиком.
pub async fn bytes(request: reqwest::RequestBuilder) -> Result<Vec<u8>, String> {
    let mut attempt = 1;
    loop {
        let Some(current) = request.try_clone() else {
            return Err("запрос нельзя повторить".into());
        };
        let result = async {
            let response = current.send().await?.error_for_status()?;
            response.bytes().await
        }
        .await;
        match result {
            Ok(body) => return Ok(body.to_vec()),
            Err(error) if attempt < ATTEMPTS && temporary(&error) => {
                tokio::time::sleep(Duration::from_millis(400 * u64::from(attempt))).await;
                attempt += 1;
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

pub async fn json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let body = bytes(client()?.get(url)).await?;
    serde_json::from_slice(&body).map_err(|e| format!("Непонятный ответ сервера: {e}"))
}
