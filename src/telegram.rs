use crate::config::{TelegramBotConnection, TelegramHostConnection};
use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
struct UpdateResponse {
    ok: bool,
    result: Vec<Update>,
}

#[derive(Debug, Deserialize)]
struct Update {
    update_id: i64,
    message: Option<Message>,
}

#[derive(Debug, Deserialize)]
struct Message {
    chat: Chat,
    from: Option<User>,
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Chat {
    id: i64,
}

#[derive(Debug, Deserialize)]
struct User {
    id: i64,
}

#[derive(Debug)]
pub struct IncomingCommand {
    pub text: String,
    pub user_id: Option<i64>,
    pub authorized: bool,
}

pub struct Telegram {
    client: Client,
    bot: TelegramBotConnection,
    host: TelegramHostConnection,
    offset: i64,
}

impl Telegram {
    pub fn new(bot: TelegramBotConnection, host: TelegramHostConnection) -> Self {
        Self {
            client: Client::new(),
            bot,
            host,
            offset: 0,
        }
    }

    pub async fn send(&self, text: &str) -> Result<()> {
        let url = format!("https://api.telegram.org/bot{}/sendMessage", self.bot.token);
        let response = self
            .client
            .post(url)
            .json(&json!({
                "chat_id": self.host.chat_id,
                "text": text,
                "disable_web_page_preview": true
            }))
            .send()
            .await
            .context("failed to send Telegram message")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Telegram sendMessage failed ({status}): {body}");
        }
        Ok(())
    }

    pub async fn next_command(&mut self) -> Result<Option<IncomingCommand>> {
        let url = format!("https://api.telegram.org/bot{}/getUpdates", self.bot.token);
        let response = self
            .client
            .post(url)
            .json(&json!({
                "offset": self.offset,
                "timeout": 30,
                "allowed_updates": ["message"]
            }))
            .send()
            .await
            .context("failed to poll Telegram updates")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Telegram getUpdates failed ({status}): {body}");
        }

        let updates: UpdateResponse = response
            .json()
            .await
            .context("invalid Telegram getUpdates response")?;
        if !updates.ok {
            anyhow::bail!("Telegram getUpdates returned ok=false");
        }

        for update in updates.result {
            self.offset = update.update_id.saturating_add(1);
            if let Some(message) = update.message {
                if message.chat.id == self.host.chat_id {
                    if let Some(text) = message.text {
                        let user_id = message.from.map(|user| user.id);
                        return Ok(Some(IncomingCommand {
                            text,
                            user_id,
                            authorized: is_authorized(
                                message.chat.id,
                                user_id,
                                self.host.chat_id,
                                &self.host.admin_ids,
                            ),
                        }));
                    }
                }
            }
        }

        Ok(None)
    }
}

pub fn is_authorized(
    chat_id: i64,
    user_id: Option<i64>,
    host_chat_id: i64,
    admin_ids: &[i64],
) -> bool {
    chat_id == host_chat_id && user_id.is_some_and(|user_id| admin_ids.contains(&user_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_host_chat_and_allowlisted_user() {
        assert!(is_authorized(100, Some(200), 100, &[200]));
        assert!(!is_authorized(999, Some(200), 100, &[200]));
        assert!(!is_authorized(100, Some(201), 100, &[200]));
        assert!(!is_authorized(100, None, 100, &[200]));
    }
}
