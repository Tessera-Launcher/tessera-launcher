use iced::futures::channel::mpsc::UnboundedReceiver;
use lighty_launcher::auth::{
    AuthError, AuthProvider, Authenticator, ExposeSecret, MicrosoftAuth, SecretString, UserProfile,
};

use crate::backend::worker;

pub const DEFAULT_CLIENT_ID: &str = "c36a9fb6-4f2a-41ff-90bd-ae7cc92031eb";

const SERVICE: &str = "tessera-launcher";
const LEGACY_USER: &str = "microsoft-refresh-token";

#[derive(Debug, Clone)]
pub enum AuthStep {
    Code { code: String, url: String },
    Done(Box<UserProfile>),
    Failed(String),
}

pub fn resolve_client_id() -> String {
    std::env::var("TESSERA_CLIENT_ID")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| DEFAULT_CLIENT_ID.to_string())
}

pub fn explain(error: &str) -> String {
    let lower = error.to_lowercase();
    if lower.contains("doesn't own minecraft")
        || lower.contains("does not own minecraft")
        || lower.contains("2148916233")
    {
        tr!(
            "На этом аккаунте Microsoft нет лицензии Minecraft Java Edition.",
            "This Microsoft account doesn't own Minecraft Java Edition."
        )
        .into()
    } else if lower.contains("xbox live is not available") || lower.contains("2148916238") {
        tr!(
            "Xbox Live недоступен в вашем регионе или аккаунт не подтверждён.",
            "Xbox Live is unavailable in your region or the account isn't verified."
        )
        .into()
    } else if lower.contains("invalid app registration") {
        tr!(
            "Этот Application ID не одобрен Mojang для доступа к Minecraft Services.",
            "Mojang hasn't approved this Application ID for Minecraft Services."
        )
        .into()
    } else if lower.contains("aadsts70002") {
        tr!(
            "В регистрации Azure не включён «Allow public client flows».",
            "“Allow public client flows” is off in the Azure registration."
        )
        .into()
    } else if lower.contains("aadsts700016") || lower.contains("aadsts901002") {
        tr!(
            "Неверный Application (client) ID.",
            "Invalid Application (client) ID."
        )
        .into()
    } else if lower.contains("device code expired")
        || lower.contains("expired_token")
        || lower.contains("authentication timeout")
    {
        tr!(
            "Код входа истёк, нажмите «Войти» ещё раз.",
            "The sign-in code expired, press “Sign in” again."
        )
        .into()
    } else if lower.contains("user cancelled") || lower.contains("authorization_declined") {
        tr!("Вход отменён.", "Sign-in cancelled.").into()
    } else if lower.contains("network error") {
        tr!(
            "Нет связи с Microsoft. Проверьте интернет и нажмите «Войти».",
            "Can't reach Microsoft. Check your connection and press “Sign in”."
        )
        .into()
    } else if lower.contains("token expired or invalid") {
        tr!(
            "Срок действия токена истёк, войдите заново.",
            "The session expired, sign in again."
        )
        .into()
    } else {
        error.to_string()
    }
}

fn key(uuid: Option<&str>) -> String {
    match uuid {
        Some(uuid) => format!("microsoft-{}", uuid.replace('-', "")),
        None => LEGACY_USER.to_string(),
    }
}

fn entry(uuid: Option<&str>) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new(SERVICE, &key(uuid))
}

fn remember_token_sync(uuid: &str, token: &str) -> Result<(), String> {
    entry(Some(uuid))
        .and_then(|e| e.set_password(token))
        .map_err(|e| {
            trf!(
                "Не удалось сохранить вход: {e}",
                "Couldn't save the sign-in: {e}"
            )
        })?;
    forget_sync(None);
    Ok(())
}

async fn remember_async(profile: &UserProfile) -> Result<(), String> {
    let token = match &profile.provider {
        AuthProvider::Microsoft {
            refresh_token: Some(token),
            ..
        } => token.expose_secret().to_string(),
        _ => return Ok(()),
    };
    let uuid = profile.uuid.clone();
    tokio::task::spawn_blocking(move || remember_token_sync(&uuid, &token))
        .await
        .map_err(|e| {
            trf!(
                "Не удалось сохранить вход: {e}",
                "Couldn't save the sign-in: {e}"
            )
        })?
}

fn saved_token_sync(uuid: Option<&str>) -> Option<SecretString> {
    entry(uuid)
        .and_then(|e| e.get_password())
        .ok()
        .map(SecretString::from)
}

async fn saved_token_async(uuid: Option<String>) -> Option<SecretString> {
    tokio::task::spawn_blocking(move || saved_token_sync(uuid.as_deref()))
        .await
        .ok()
        .flatten()
}

fn forget_sync(uuid: Option<&str>) {
    let _ = entry(uuid).and_then(|e| e.delete_credential());
}

pub fn forget(uuid: &str) {
    forget_sync(Some(uuid));
    forget_sync(None);
}

async fn forget_async(uuid: Option<String>) {
    let _ = tokio::task::spawn_blocking(move || forget_sync(uuid.as_deref())).await;
}

pub fn sign_in(client_id: String, uuid: Option<String>) -> UnboundedReceiver<AuthStep> {
    worker(move |sender| async move {
        if let Some(uuid) = &uuid {
            match refreshed(&client_id, Some(uuid)).await {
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

pub async fn refreshed(client_id: &str, uuid: Option<&str>) -> Result<Option<UserProfile>, String> {
    let owned = uuid.map(str::to_string);
    let Some(token) = saved_token_async(owned.clone()).await else {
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
            forget_async(owned).await;
            Ok(None)
        }
        Err(error) => Err(error.to_string()),
    }
}

pub fn restore(client_id: String, uuid: Option<String>) -> UnboundedReceiver<AuthStep> {
    worker(move |sender| async move {
        let step = match refreshed(&client_id, uuid.as_deref()).await {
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
