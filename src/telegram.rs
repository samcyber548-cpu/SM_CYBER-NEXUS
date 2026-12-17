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
    callback_query: Option<CallbackQuery>,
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

#[derive(Debug, Deserialize)]
struct CallbackQuery {
    id: String,
    from: User,
    data: Option<String>,
    message: Option<CallbackMessage>,
}

#[derive(Debug, Deserialize)]
struct CallbackMessage {
    chat: Chat,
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

    pub async fn send_main_menu(
        &self,
        dashboard_url: Option<&str>,
        brand_name: &str,
    ) -> Result<()> {
        let mut buttons = self.dashboard_buttons(dashboard_url);
        buttons.extend([
            vec![
                json!({ "text": "AI Health", "callback_data": "/ai" }),
                json!({ "text": "API Health", "callback_data": "/api" }),
            ],
            vec![
                json!({ "text": "Server Status", "callback_data": "/status" }),
                json!({ "text": "Full Report", "callback_data": "/report" }),
            ],
            vec![
                json!({ "text": "Recent Events", "callback_data": "/events" }),
                json!({ "text": "Security", "callback_data": "/security" }),
            ],
            vec![
                json!({ "text": "Website", "callback_data": "/website" }),
                json!({ "text": "Database", "callback_data": "/database" }),
            ],
            vec![json!({ "text": "Help", "callback_data": "/help" })],
        ]);
        self.send_menu(&format!("{brand_name}\n\nControl center menu"), buttons)
            .await
    }

    pub async fn send_dashboard_menu(
        &self,
        dashboard_url: Option<&str>,
        brand_name: &str,
    ) -> Result<()> {
        let mut buttons = self.dashboard_buttons(dashboard_url);
        buttons.extend([
            vec![
                json!({ "text": "Server Status", "callback_data": "/status" }),
                json!({ "text": "Recent Events", "callback_data": "/events" }),
            ],
            vec![
                json!({ "text": "Security", "callback_data": "/security" }),
                json!({ "text": "Full Report", "callback_data": "/report" }),
            ],
        ]);
        self.send_menu(
            &format!("{brand_name}\n\nDashboard and monitoring options"),
            buttons,
        )
        .await
    }

    pub async fn send_ai_menu(&self, dashboard_url: Option<&str>, brand_name: &str) -> Result<()> {
        let mut buttons = self.dashboard_buttons(dashboard_url);
        buttons.extend([
            vec![
                json!({ "text": "AI Health", "callback_data": "/ai" }),
                json!({ "text": "API Health", "callback_data": "/api" }),
            ],
            vec![
                json!({ "text": "Website", "callback_data": "/website" }),
                json!({ "text": "Database", "callback_data": "/database" }),
            ],
            vec![json!({ "text": "Full Report", "callback_data": "/report" })],
        ]);
        self.send_menu(
            &format!("{brand_name}\n\nAI and application monitoring menu"),
            buttons,
        )
        .await
    }

    fn dashboard_buttons(&self, dashboard_url: Option<&str>) -> Vec<Vec<serde_json::Value>> {
        let mut buttons = Vec::new();
        if let Some(url) = dashboard_url {
            let open_button = if url.starts_with("https://") {
                json!({ "text": "Open Dashboard", "web_app": { "url": url } })
            } else {
                json!({ "text": "Open Dashboard", "url": url })
            };
            buttons.push(vec![open_button]);
        }
        buttons
    }

    async fn send_menu(&self, text: &str, buttons: Vec<Vec<serde_json::Value>>) -> Result<()> {
        let url = format!("https://api.telegram.org/bot{}/sendMessage", self.bot.token);
        let response = self
            .client
            .post(url)
            .json(&json!({
                "chat_id": self.host.chat_id,
                "text": text,
                "reply_markup": {
                    "inline_keyboard": buttons
                }
            }))
            .send()
            .await
            .context("failed to send Telegram dashboard menu")?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Telegram dashboard menu failed ({status}): {body}");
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
                "allowed_updates": ["message", "callback_query"]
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
            if let Some(callback) = update.callback_query {
                if callback
                    .message
                    .as_ref()
                    .is_some_and(|message| message.chat.id == self.host.chat_id)
                {
                    self.answer_callback(&callback.id).await?;
                    if let Some(data) = callback.data {
                        return Ok(Some(IncomingCommand {
                            text: data,
                            user_id: Some(callback.from.id),
                            authorized: is_authorized(
                                callback
                                    .message
                                    .as_ref()
                                    .map(|message| message.chat.id)
                                    .unwrap_or_default(),
                                Some(callback.from.id),
                                self.host.chat_id,
                                &self.host.admin_ids,
                            ),
                        }));
                    }
                }
            }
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

    async fn answer_callback(&self, callback_id: &str) -> Result<()> {
        let url = format!(
            "https://api.telegram.org/bot{}/answerCallbackQuery",
            self.bot.token
        );
        let response = self
            .client
            .post(url)
            .json(&json!({ "callback_query_id": callback_id }))
            .send()
            .await
            .context("failed to answer Telegram callback")?;
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("Telegram answerCallbackQuery failed ({status}): {body}");
        }
        Ok(())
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
