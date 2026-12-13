//! Чистая модель: время передаётся явно, I/O выражается командами.
use super::backend::Response;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use dc_core::{Event, Message, Snowflake, State};
use dc_types::MessageUpdate;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    History {
        channel: Snowflake,
        before: Option<Snowflake>,
    },
    Send {
        channel: Snowflake,
        content: String,
        reply: Option<Snowflake>,
    },
    Edit {
        channel: Snowflake,
        message: Snowflake,
        content: String,
    },
    Delete {
        channel: Snowflake,
        message: Snowflake,
    },
    React {
        channel: Snowflake,
        message: Snowflake,
        emoji: String,
    },
    Ack {
        channel: Snowflake,
        message: Snowflake,
    },
    Typing {
        channel: Snowflake,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Channels,
    Messages,
    Input,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Compose,
    Reply(Snowflake),
    Edit(Snowflake),
    React(Snowflake),
    Delete(Snowflake),
}
#[derive(Debug, Clone)]
pub struct Destination {
    pub id: Snowflake,
    pub label: String,
}

pub struct App {
    pub state: State,
    pub destinations: Vec<Destination>,
    pub channel_selection: usize,
    pub channel: Option<Snowflake>,
    pub focus: Focus,
    pub mode: Mode,
    pub input: String,
    pub status: String,
    pub quit: bool,
    pub pending: bool,
    pub message_scroll: usize,
    epoch: u64,
    selected: Option<Snowflake>,
    messages: BTreeMap<(Snowflake, Snowflake), Message>,
    deleted: BTreeSet<(Snowflake, Snowflake)>,
    updates: BTreeMap<(Snowflake, Snowflake), Vec<MessageUpdate>>,
    reactions: Vec<Event>,
    typing: BTreeMap<(Snowflake, Snowflake), u64>,
    last_typing: Option<(Snowflake, u64)>,
    submission: Option<(Option<Snowflake>, Mode, String)>,
}

impl App {
    pub fn new(state: State) -> Self {
        let mut app = Self {
            state,
            destinations: vec![],
            channel_selection: 0,
            channel: None,
            focus: Focus::Channels,
            mode: Mode::Compose,
            input: String::new(),
            status: "Выберите канал и нажмите Enter".into(),
            quit: false,
            pending: false,
            message_scroll: 0,
            epoch: 0,
            selected: None,
            messages: BTreeMap::new(),
            deleted: BTreeSet::new(),
            updates: BTreeMap::new(),
            reactions: Vec::new(),
            typing: BTreeMap::new(),
            last_typing: None,
            submission: None,
        };
        app.refresh_destinations();
        app
    }

    pub fn epoch(&self) -> u64 {
        self.epoch
    }
    pub fn reset(&mut self, state: State) {
        let epoch = self.epoch.saturating_add(1);
        *self = Self::new(state);
        self.epoch = epoch;
    }
    pub fn complete_epoch(&mut self, epoch: u64, command: &Command, result: Result<Response, ()>) {
        if epoch == self.epoch {
            self.complete(command, result);
        }
    }
    pub fn prune(&mut self, now: u64) {
        self.typing.retain(|_, until| *until > now);
        while self.messages.len() > 1000 {
            self.messages.pop_first();
        }
        while self.updates.len() > 1000 {
            self.updates.pop_first();
        }
        while self.deleted.len() > 1000 {
            self.deleted.pop_first();
        }
        if self.reactions.len() > 1000 {
            self.reactions.drain(..self.reactions.len() - 1000);
        }
        self.normalize_selection();
    }

    pub fn refresh_destinations(&mut self) {
        let previous = self.destinations.get(self.channel_selection).map(|d| d.id);
        let mut choices: Vec<_> = self
            .state
            .channels
            .values()
            .filter(|c| matches!(c.kind, 0 | 1 | 3 | 5 | 10 | 11 | 12))
            .map(|c| {
                let group = c
                    .guild_id
                    .map(|g| {
                        self.state
                            .guilds
                            .get(&g)
                            .map(|g| g.name.clone())
                            .unwrap_or_else(|| format!("Сервер {g}"))
                    })
                    .unwrap_or_else(|| "ЛС".into());
                let name = c.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| {
                    let names = c
                        .recipients
                        .iter()
                        .map(|u| u.username.as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    if names.is_empty() {
                        c.id.to_string()
                    } else {
                        names
                    }
                });
                (
                    group.clone(),
                    name.clone(),
                    Destination {
                        id: c.id,
                        label: format!("{group} / {name}"),
                    },
                )
            })
            .collect();
        choices.sort_by(|a, b| (&a.0, &a.1, a.2.id).cmp(&(&b.0, &b.1, b.2.id)));
        self.destinations = choices.into_iter().map(|(_, _, d)| d).collect();
        self.channel_selection = previous
            .and_then(|id| self.destinations.iter().position(|d| d.id == id))
            .unwrap_or(0);
        if self
            .channel
            .is_some_and(|id| !self.destinations.iter().any(|d| d.id == id))
        {
            self.channel = None;
            self.selected = None;
            self.input.clear();
            self.mode = Mode::Compose;
        }
    }

    pub fn messages(&self) -> Vec<&Message> {
        self.messages
            .values()
            .filter(|m| Some(m.channel_id) == self.channel)
            .collect()
    }
    pub fn selected_message(&self) -> Option<&Message> {
        self.messages.get(&(self.channel?, self.selected?))
    }
    fn normalize_selection(&mut self) {
        if self.selected_message().is_none() {
            self.selected = self.messages().last().map(|m| m.id);
        }
    }
    fn move_message(&mut self, delta: isize) {
        self.message_scroll = 0;
        let messages = self.messages();
        if messages.is_empty() {
            self.selected = None;
            return;
        }
        let current = messages
            .iter()
            .position(|m| Some(m.id) == self.selected)
            .unwrap_or(messages.len() - 1);
        self.selected =
            Some(messages[current.saturating_add_signed(delta).min(messages.len() - 1)].id);
    }
    pub fn history(&mut self, channel: Snowflake, messages: Vec<Message>) {
        if Some(channel) != self.channel {
            return;
        }
        let follow = self.selected == self.messages().last().map(|m| m.id);
        for mut m in messages {
            if m.channel_id != channel {
                continue;
            }
            let key = (channel, m.id);
            if self.deleted.contains(&key) {
                continue;
            }
            if let Some(updates) = self.updates.get(&key) {
                for update in updates {
                    patch(&mut m, update);
                }
            }
            self.messages.entry(key).or_insert(m);
        }
        if Some(channel) == self.channel && follow {
            self.selected = self.messages().last().map(|m| m.id);
        }
        self.normalize_selection();
        let reactions = std::mem::take(&mut self.reactions);
        for event in reactions {
            self.event(&event, 0);
        }
        self.prune(0);
    }
    fn insert_live(&mut self, mut message: Message) {
        if Some(message.channel_id) != self.channel {
            return;
        }
        let follow = self.selected == self.messages().last().map(|m| m.id);
        let key = (message.channel_id, message.id);
        if !self.deleted.contains(&key) {
            if let Some(updates) = self.updates.get(&key) {
                for update in updates {
                    patch(&mut message, update);
                }
            }
            if let Some(existing) = self.messages.get(&key) {
                message.reactions.clone_from(&existing.reactions);
            }
            self.messages.insert(key, message);
        }
        if follow {
            self.selected = self.messages().last().map(|m| m.id);
        }
        self.normalize_selection();
    }
    pub fn event(&mut self, event: &Event, now: u64) {
        match event {
            Event::MessageCreate(m) => {
                self.typing.remove(&(m.channel_id, m.author.id));
                self.insert_live(m.clone());
            }
            Event::MessageUpdate(u) => {
                if Some(u.channel_id) != self.channel {
                    return;
                }
                let key = (u.channel_id, u.id);
                if let Some(m) = self.messages.get_mut(&key) {
                    patch(m, u);
                }
                let updates = self.updates.entry(key).or_default();
                if let Some(previous) = updates.first_mut() {
                    merge_update(previous, u);
                } else {
                    updates.push(u.clone());
                }
            }
            Event::MessageDelete(d) => {
                if Some(d.channel_id) != self.channel {
                    return;
                }
                self.remove_message(d.channel_id, d.id);
            }
            Event::Unknown { name, data } if name == "TYPING_START" => {
                if let (Some(c), Some(u)) = (data.get("channel_id"), data.get("user_id"))
                    && let (Ok(c), Ok(u)) = (
                        serde_json::from_value::<Snowflake>(c.clone()),
                        serde_json::from_value::<Snowflake>(u.clone()),
                    )
                    && self.state.user.as_ref().map(|me| me.id) != Some(u)
                    && Some(c) == self.channel
                {
                    self.typing.insert((c, u), now.saturating_add(8000));
                }
            }
            Event::MessageReactionAdd(r) | Event::MessageReactionRemove(r) => {
                if Some(r.channel_id) != self.channel {
                    return;
                }
                if let Some(m) = self.messages.get_mut(&(r.channel_id, r.message_id)) {
                    let add = matches!(event, Event::MessageReactionAdd(_));
                    if let Some(reaction) = m.reactions.iter_mut().find(|v| v.emoji == r.emoji) {
                        reaction.count = if add {
                            reaction.count.saturating_add(1)
                        } else {
                            reaction.count.saturating_sub(1)
                        };
                        if self.state.user.as_ref().map(|u| u.id) == Some(r.user_id) {
                            reaction.me = add;
                        }
                    } else if add {
                        m.reactions.push(dc_core::Reaction {
                            count: 1,
                            emoji: r.emoji.clone(),
                            me: self.state.user.as_ref().map(|u| u.id) == Some(r.user_id),
                            me_burst: false,
                            count_details: Default::default(),
                        });
                    }
                    m.reactions.retain(|r| r.count > 0);
                } else {
                    self.reactions.push(event.clone());
                }
            }
            _ => {}
        }
        self.prune(now);
    }
    fn remove_message(&mut self, channel: Snowflake, message: Snowflake) {
        self.deleted.insert((channel, message));
        self.messages.remove(&(channel, message));
        self.updates.remove(&(channel, message));
        self.normalize_selection();
    }
    pub fn typing_text(&self, now: u64) -> String {
        let users = self
            .typing
            .iter()
            .filter(|((c, _), until)| Some(*c) == self.channel && **until > now)
            .map(|((_, u), _)| u.to_string())
            .collect::<Vec<_>>();
        if users.is_empty() {
            String::new()
        } else {
            format!("Набирают: {}", users.join(", "))
        }
    }

    pub fn key(&mut self, key: KeyEvent, now: u64) -> Option<Command> {
        if self.focus == Focus::Messages && key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Down => {
                    self.message_scroll = self.message_scroll.saturating_add(1).min(10000);
                    return None;
                }
                KeyCode::Up => {
                    self.message_scroll = self.message_scroll.saturating_sub(1);
                    return None;
                }
                _ => {}
            }
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return None;
        }
        match key.code {
            KeyCode::Tab => {
                self.focus = match self.focus {
                    Focus::Channels => Focus::Messages,
                    Focus::Messages => Focus::Input,
                    Focus::Input => Focus::Channels,
                };
                return None;
            }
            KeyCode::BackTab => {
                self.focus = match self.focus {
                    Focus::Channels => Focus::Input,
                    Focus::Messages => Focus::Channels,
                    Focus::Input => Focus::Messages,
                };
                return None;
            }
            KeyCode::Esc => {
                if !self.pending {
                    self.mode = Mode::Compose;
                    self.input.clear();
                }
                self.focus = Focus::Messages;
                return None;
            }
            _ => {}
        }
        match self.focus {
            Focus::Channels => match key.code {
                KeyCode::Up => self.channel_selection = self.channel_selection.saturating_sub(1),
                KeyCode::Down => {
                    self.channel_selection = self
                        .channel_selection
                        .saturating_add(1)
                        .min(self.destinations.len().saturating_sub(1))
                }
                KeyCode::Enter if !self.pending => {
                    let channel = self.destinations.get(self.channel_selection)?.id;
                    self.channel = Some(channel);
                    self.messages.clear();
                    self.updates.clear();
                    self.deleted.clear();
                    self.reactions.clear();
                    self.typing.clear();
                    self.message_scroll = 0;
                    self.selected = None;
                    self.input.clear();
                    self.mode = Mode::Compose;
                    self.normalize_selection();
                    self.focus = Focus::Input;
                    return Some(Command::History {
                        channel,
                        before: None,
                    });
                }
                _ => {}
            },
            Focus::Messages => match key.code {
                KeyCode::Up => self.move_message(-1),
                KeyCode::Down => self.move_message(1),
                KeyCode::PageDown => self.move_message(10),
                KeyCode::Home => self.selected = self.messages().first().map(|m| m.id),
                KeyCode::End => self.selected = self.messages().last().map(|m| m.id),
                KeyCode::PageUp => {
                    self.move_message(-10);
                    return Some(Command::History {
                        channel: self.channel?,
                        before: self.messages().first().map(|m| m.id),
                    });
                }
                _ if self.pending => {}
                KeyCode::Char('a') => {
                    return Some(Command::Ack {
                        channel: self.channel?,
                        message: self.messages().last()?.id,
                    });
                }
                KeyCode::Char('r' | 'e' | '+' | 'd') => {
                    let m = self.selected_message()?;
                    let id = m.id;
                    let own = self.state.user.as_ref().map(|u| u.id) == Some(m.author.id);
                    match key.code {
                        KeyCode::Char('r') => {
                            self.mode = Mode::Reply(id);
                            self.input.clear();
                        }
                        KeyCode::Char('+') => {
                            self.mode = Mode::React(id);
                            self.input.clear();
                        }
                        KeyCode::Char('e') if own => {
                            let text = m.content.clone();
                            self.mode = Mode::Edit(id);
                            self.input = text;
                        }
                        KeyCode::Char('d') if own => {
                            self.mode = Mode::Delete(id);
                            self.input.clear();
                        }
                        _ => {
                            self.status = "Можно менять только свои сообщения".into();
                            return None;
                        }
                    }
                    self.focus = Focus::Input;
                }
                KeyCode::Char('i') => self.focus = Focus::Input,
                _ => {}
            },
            Focus::Input if !self.pending => {
                let channel = self.channel?;
                match key.code {
                    KeyCode::Enter => {
                        let command = match self.mode {
                            Mode::Delete(message) => Command::Delete { channel, message },
                            _ if self.input.trim().is_empty() => return None,
                            Mode::Compose => Command::Send {
                                channel,
                                content: self.input.clone(),
                                reply: None,
                            },
                            Mode::Reply(message) => Command::Send {
                                channel,
                                content: self.input.clone(),
                                reply: Some(message),
                            },
                            Mode::Edit(message) => Command::Edit {
                                channel,
                                message,
                                content: self.input.clone(),
                            },
                            Mode::React(message) => Command::React {
                                channel,
                                message,
                                emoji: self.input.trim().to_owned(),
                            },
                        };
                        self.pending = true;
                        if let Mode::Edit(message) = self.mode {
                            self.updates.remove(&(channel, message));
                        }
                        self.submission = Some((self.channel, self.mode, self.input.clone()));
                        return Some(command);
                    }
                    KeyCode::Backspace => {
                        self.input.pop();
                    }
                    KeyCode::Char(c)
                        if !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                            && !c.is_control()
                            && !matches!(self.mode, Mode::Delete(_)) =>
                    {
                        if self.input.chars().count() < 2000 {
                            self.input.push(c);
                        }
                        if matches!(self.mode, Mode::Compose | Mode::Reply(_) | Mode::Edit(_))
                            && self
                                .last_typing
                                .is_none_or(|(c, t)| c != channel || now.saturating_sub(t) >= 5000)
                        {
                            self.last_typing = Some((channel, now));
                            return Some(Command::Typing { channel });
                        }
                    }
                    _ => {}
                }
            }
            Focus::Input => {}
        }
        None
    }
    pub fn finish_submission(&mut self, success: bool) {
        self.pending = false;
        if let Some((channel, mode, input)) = self.submission.take()
            && success
            && self.channel == channel
            && self.mode == mode
            && self.input == input
        {
            self.input.clear();
            self.mode = Mode::Compose;
        }
    }
    pub fn complete(&mut self, command: &Command, result: Result<Response, ()>) {
        let submission = matches!(
            command,
            Command::Send { .. }
                | Command::Edit { .. }
                | Command::Delete { .. }
                | Command::React { .. }
        );
        if submission {
            self.finish_submission(result.is_ok());
        }
        match result {
            Ok(Response::Messages(messages)) => {
                if let Command::History { channel, .. } = command {
                    self.history(*channel, messages);
                } else {
                    for message in messages {
                        self.insert_live(message);
                    }
                }
                self.status = "Готово".into();
            }
            Ok(Response::Done) => {
                if let Command::Delete { channel, message } = command {
                    self.remove_message(*channel, *message);
                }
                self.status = "Готово".into();
            }
            Err(()) => {
                self.status =
                    "Запрос не выполнен; ввод сохранён. Проверьте соединение и права".into()
            }
        }
    }
}

fn patch(message: &mut Message, update: &MessageUpdate) {
    if let Some(v) = &update.content {
        message.content.clone_from(v);
    }
    if let Some(v) = &update.author {
        message.author.clone_from(v);
    }
    if let Some(v) = &update.attachments {
        message.attachments.clone_from(v);
    }
    if let Some(v) = &update.reactions {
        message.reactions.clone_from(v);
    }
    if let Some(v) = update.pinned {
        message.pinned = v;
    }
    if let Some(v) = &update.edited_timestamp {
        message.edited_timestamp.clone_from(v);
    }
}

fn merge_update(previous: &mut MessageUpdate, next: &MessageUpdate) {
    if next.content.is_some() {
        previous.content.clone_from(&next.content);
    }
    if next.author.is_some() {
        previous.author.clone_from(&next.author);
    }
    if next.attachments.is_some() {
        previous.attachments.clone_from(&next.attachments);
    }
    if next.reactions.is_some() {
        previous.reactions.clone_from(&next.reactions);
    }
    if next.pinned.is_some() {
        previous.pinned = next.pinned;
    }
    if next.edited_timestamp.is_some() {
        previous.edited_timestamp.clone_from(&next.edited_timestamp);
    }
}
