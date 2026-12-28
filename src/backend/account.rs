//! Вход через Microsoft (device code) и хранение refresh-токена в связке ключей.
//!
//! Важно: `keyring` через Secret Service (`zbus`) использует блокирующий API,
//! который внутри создаёт собственный Tokio runtime и вызывает `block_on`.
//! Если вызвать его из async-задачи Tokio, процесс паникует:
//!     Cannot start a runtime from within a runtime.
//! Поэтому все обращения к keyring из async-кода идут через
//! `tokio::task::spawn_blocking`.

use iced::futures::channel::mpsc::UnboundedReceiver;
use lighty_launcher::auth::{
    AuthError, AuthProvider, Authenticator, ExposeSecret, MicrosoftAuth, SecretString, UserProfile,
};

use crate::backend::worker;

/// Публичный Azure Application (client) ID, одобренный Mojang для доступа к
/// Minecraft Services (приложение Prism Launcher). Работает с личными
/// Microsoft-аккаунтами через endpoint `/consumers`, который использует
/// `lighty-auth`.
pub const DEFAULT_CLIENT_ID: &str = "c36a9fb6-4f2a-41ff-90bd-ae7cc92031eb";

const SERVICE: &str = "tessera-launcher";
const USER: &str = "microsoft-refresh-token";

#[derive(Debug, Clone)]
pub enum AuthStep {
    Code { code: String, url: String },
    Done(Box<UserProfile>),
    Failed(String),
}

/// Встроенный ID; переменная окружения оставлена для своего приложения.
pub fn resolve_client_id() -> String {
    std::env::var("TESSERA_CLIENT_ID")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| DEFAULT_CLIENT_ID.to_string())
}

/// Переводит ошибки Microsoft / Xbox / Minecraft в понятное сообщение.
pub fn explain(error: &str) -> String {
    let lower = error.to_lowercase();
    if lower.contains("doesn't own minecraft")
        || lower.contains("does not own minecraft")
        || lower.contains("2148916233")
    {
        "На этом аккаунте Microsoft нет лицензии Minecraft Java Edition.".into()
    } else if lower.contains("xbox live is not available") || lower.contains("2148916238") {
        "Xbox Live недоступен в вашем регионе или аккаунт не подтверждён.".into()
    } else if lower.contains("invalid app registration") {
        "Этот Application ID не одобрен Mojang для доступа к Minecraft Services.".into()
    } else if lower.contains("aadsts70002") {
        "В регистрации Azure не включён «Allow public client flows».".into()
    } else if lower.contains("aadsts700016") || lower.contains("aadsts901002") {
        "Неверный Application (client) ID.".into()
    } else if lower.contains("device code expired")
        || lower.contains("expired_token")
        || lower.contains("authentication timeout")
    {
        "Код входа истёк, нажмите «Войти» ещё раз.".into()
    } else if lower.contains("user cancelled") || lower.contains("authorization_declined") {
        "Вход отменён.".into()
    } else if lower.contains("network error") {
        "Нет связи с Microsoft. Проверьте интернет и нажмите «Войти».".into()
    } else if lower.contains("token expired or invalid") {
        "Срок действия токена истёк, войдите заново.".into()
    } else {
        error.to_string()
    }
}

fn entry() -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new(SERVICE, USER)
}

fn remember_token_sync(token: &str) -> Result<(), String> {
    entry()
        .and_then(|e| e.set_password(token))
        .map_err(|e| format!("Не удалось сохранить вход: {e}"))
}

/// Async-версия для использования внутри Tokio: блокирующий вызов keyring
/// уходит в blocking-pool, чтобы `zbus` не пытался вложить свой runtime.
async fn remember_async(profile: &UserProfile) -> Result<(), String> {
    let token = match &profile.provider {
        AuthProvider::Microsoft {
            refresh_token: Some(token),
            ..
        } => token.expose_secret().to_string(),
        _ => return Ok(()),
    };
    tokio::task::spawn_blocking(move || remember_token_sync(&token))
        .await
        .map_err(|e| format!("Не удалось сохранить вход: {e}"))?
}

fn saved_token_sync() -> Option<SecretString> {
    entry()
        .and_then(|e| e.get_password())
        .ok()
        .map(SecretString::from)
}

async fn saved_token_async() -> Option<SecretString> {
    tokio::task::spawn_blocking(saved_token_sync)
        .await
        .ok()
        .flatten()
}

fn forget_sync() {
    let _ = entry().and_then(|e| e.delete_credential());
}

/// Синхронная версия. Не вызывать из async-контекста напрямую —
/// см. `forget_async`.
///
/// Выполняется синхронно, чтобы удаление старого токена не перезаписало
/// свежий токен, сохранённый только что вошедшим пользователем.
pub fn forget() {
    forget_sync();
}

async fn forget_async() {
    let _ = tokio::task::spawn_blocking(forget_sync).await;
}

/// Сначала пробует сохранённый вход и только потом просит код.
pub fn sign_in(client_id: String) -> UnboundedReceiver<AuthStep> {
    worker(move |sender| async move {
        match refreshed(&client_id).await {
            Ok(Some(profile)) => {
                let _ = sender.unbounded_send(AuthStep::Done(Box::new(profile)));
                return;
            }
            Err(error) => {
                let _ = sender.unbounded_send(AuthStep::Failed(error));
                return;
            }
            Ok(None) => {}
        }
        let mut auth = MicrosoftAuth::new(client_id);
        let code_sender = sender.clone();
        auth.set_device_code_callback(move |code, url| {
            let _ = code_sender.unbounded_send(AuthStep::Code {
                code: code.to_string(),
                url: url.to_string(),
            });
        });
        let step = match auth.authenticate(None).await {
            Ok(profile) => {
                if let Err(error) = remember_async(&profile).await {
                    eprintln!("{error}");
                }
                AuthStep::Done(Box::new(profile))
            }
            Err(error) => AuthStep::Failed(error.to_string()),
        };
        let _ = sender.unbounded_send(step);
    })
}

/// Новый профиль по сохранённому токену.
///
/// `Ok(None)` — сохранённого входа нет или он отозван (тогда токен удаляется).
/// `Err` — временный сбой: токен остаётся на месте.
pub async fn refreshed(client_id: &str) -> Result<Option<UserProfile>, String> {
    let Some(token) = saved_token_async().await else {
        return Ok(None);
    };
    let mut auth = MicrosoftAuth::new(client_id);
    match auth.authenticate_with_refresh_token(&token, None).await {
        Ok(profile) => {
            if let Err(error) = remember_async(&profile).await {
                eprintln!("{error}");
            }
            Ok(Some(profile))
        }
        Err(AuthError::InvalidToken) => {
            forget_async().await;
            Ok(None)
        }
        Err(error) => Err(error.to_string()),
    }
}

/// Тихий вход по сохранённому токену при запуске лаунчера.
pub fn restore(client_id: String) -> UnboundedReceiver<AuthStep> {
    worker(move |sender| async move {
        let step = match refreshed(&client_id).await {
            Ok(Some(profile)) => AuthStep::Done(Box::new(profile)),
            Ok(None) => return,
            Err(error) => AuthStep::Failed(error),
        };
        let _ = sender.unbounded_send(step);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_license_errors() {
        assert!(explain("This Microsoft account doesn't own Minecraft").contains("лицензии"));
        assert!(explain("HTTP 401: error 2148916233").contains("лицензии"));
        assert!(explain("Xbox Live is not available in this account's country").contains("Xbox"));
        assert!(explain("Device code expired").contains("истёк"));
        assert_eq!(explain("неизвестная ошибка"), "неизвестная ошибка");
    }

    #[test]
    fn default_client_id_is_a_uuid() {
        let bytes = DEFAULT_CLIENT_ID.as_bytes();
        assert_eq!(bytes.len(), 36);
        assert!(bytes.iter().enumerate().all(|(i, c)| {
            if i == 8 || i == 13 || i == 18 || i == 23 {
                *c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        }));
    }
}
