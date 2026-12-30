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

fn describe(error: &reqwest::Error) -> String {
    if let Some(status) = error.status() {
        return trf!("сервер ответил {status}", "the server replied {status}");
    }
    let host = error
        .url()
        .and_then(|u| u.host_str())
        .unwrap_or(tr!("серверу", "server"));
    let mut cause: &dyn std::error::Error = error;
    while let Some(next) = cause.source() {
        cause = next;
    }
    let what = if error.is_timeout() {
        tr!("не отвечает", "not responding").to_string()
    } else {
        trf!("нет соединения ({cause})", "no connection ({cause})")
    };
    trf!(
        "{host}: {what}. Проверьте интернет, VPN или прокси и повторите.",
        "{host}: {what}. Check your internet, VPN or proxy and try again."
    )
}

fn temporary(error: &reqwest::Error) -> bool {
    error
        .status()
        .is_none_or(|s| s.is_server_error() || s.as_u16() == 429)
}

pub async fn bytes(request: reqwest::RequestBuilder) -> Result<Vec<u8>, String> {
    let mut attempt = 1;
    loop {
        let Some(current) = request.try_clone() else {
            return Err(tr!("запрос нельзя повторить", "the request can't be retried").into());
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
            Err(error) => return Err(describe(&error)),
        }
    }
}

pub async fn json<T: DeserializeOwned>(url: &str) -> Result<T, String> {
    let body = bytes(client()?.get(url)).await?;
    serde_json::from_slice(&body).map_err(|e| {
        trf!(
            "Непонятный ответ сервера: {e}",
            "Unreadable server reply: {e}"
        )
    })
}
