//! Единственная граница HTTP; ошибки наружу не содержат серверных тел/секретов.
use super::model::Command;
use dc_core::{AckMessage, Client, Message, MessageHistory};

pub enum Response {
    Messages(Vec<Message>),
    Done,
}
pub trait CoreApi {
    async fn execute(&mut self, command: &Command) -> Result<Response, ()>;
}
pub async fn dispatch(core: &mut impl CoreApi, command: &Command) -> Result<Response, ()> {
    core.execute(command).await
}
impl CoreApi for Client {
    async fn execute(&mut self, command: &Command) -> Result<Response, ()> {
        let result = match command {
            Command::History { channel, before } => self
                .message_history(
                    *channel,
                    &MessageHistory {
                        limit: 50,
                        before: *before,
                        ..Default::default()
                    },
                )
                .await
                .map(Response::Messages),
            Command::Send {
                channel,
                content,
                reply,
            } => {
                let result = if let Some(message) = reply {
                    self.reply_message(*channel, *message, content, false).await
                } else {
                    self.send_message(*channel, content).await
                };
                result.map(|m| Response::Messages(vec![m]))
            }
            Command::Edit {
                channel,
                message,
                content,
            } => self
                .edit_message(*channel, *message, content)
                .await
                .map(|m| Response::Messages(vec![m])),
            Command::Delete { channel, message } => self
                .delete_message(*channel, *message)
                .await
                .map(|_| Response::Done),
            Command::React {
                channel,
                message,
                emoji,
            } => self
                .add_reaction(*channel, *message, emoji)
                .await
                .map(|_| Response::Done),
            Command::Ack { channel, message } => self
                .ack_message(*channel, *message, &AckMessage::default())
                .await
                .map(|_| Response::Done),
            Command::Typing { channel } => {
                self.trigger_typing(*channel).await.map(|_| Response::Done)
            }
        };
        result.map_err(|_| ())
    }
}
