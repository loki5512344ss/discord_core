#[path = "tui/backend.rs"]
mod backend;
#[path = "tui/model.rs"]
mod model;
#[cfg(test)]
#[path = "tui/tests.rs"]
mod tests;
#[path = "tui/view.rs"]
mod view;

use crossterm::event::{self, Event as TerminalEvent, KeyEventKind};
use dc_core::{DiscordCore, Event, Token};
use model::{App, Command};
use std::{
    env, io,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Instant,
};
use tokio::{
    sync::mpsc,
    task::JoinHandle,
    time::{Duration, interval},
};

fn configured_token(value: Option<String>) -> io::Result<Token> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(Token::new(value)),
        _ => Err(io::Error::other(
            "Задайте непустую переменную окружения DISCORD_TOKEN",
        )),
    }
}

struct TerminalGuard;
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        ratatui::restore();
    }
}
struct Worker(JoinHandle<()>);
impl Drop for Worker {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let token = configured_token(env::var("DISCORD_TOKEN").ok())?;
    if env::args_os().len() != 1 {
        return Err(io::Error::other(
            "tui не принимает аргументы; токен задаётся только через DISCORD_TOKEN",
        ));
    }
    eprintln!("Подключение…");
    let core = DiscordCore::login(token)
        .await
        .map_err(|_| io::Error::other("Не удалось подключиться: проверьте токен и соединение"))?;
    tokio::task::LocalSet::new().run_until(run(core)).await
}

async fn run(core: DiscordCore) -> io::Result<()> {
    let mut events = core.subscribe();
    let mut app = App::new(core.state().await);
    let (commands_tx, mut commands_rx) = mpsc::channel::<(u64, Command)>(16);
    let (responses_tx, mut responses_rx) = mpsc::channel(16);
    let mut http = core.http().clone();
    let epoch = Arc::new(AtomicU64::new(0));
    let worker_epoch = Arc::clone(&epoch);
    let _worker = Worker(tokio::task::spawn_local(async move {
        while let Some((generation, command)) = commands_rx.recv().await {
            if generation != worker_epoch.load(Ordering::Relaxed) {
                continue;
            }
            let result = backend::dispatch(&mut http, &command).await;
            if responses_tx
                .send((generation, command, result))
                .await
                .is_err()
            {
                break;
            }
        }
    }));
    let _terminal_guard = TerminalGuard;
    let mut terminal = ratatui::try_init()?;
    let start = Instant::now();
    let mut tick = interval(Duration::from_millis(50));
    loop {
        let now = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        app.prune(now);
        terminal.draw(|frame| view::draw(frame, &app, now))?;
        if app.quit {
            break;
        }
        tokio::select! {
            _=tokio::signal::ctrl_c()=>break,
            _=tick.tick()=>{
                // poll(0) не блокирует Tokio; ограничение защищает от голодания Gateway.
                for _ in 0..32 {
                    if !event::poll(Duration::ZERO)? {break;}
                    if let TerminalEvent::Key(key)=event::read()?
                        && key.kind!=KeyEventKind::Release
                        && let Some(command)=app.key(key,now) {
                        match commands_tx.try_send((app.epoch(),command)) {
                            Ok(())=>app.status="Запрос…".into(),
                            Err(error)=>{
                                let (_,command)=error.into_inner();
                                app.complete(&command,Err(()));
                                app.status="Очередь занята; повторите действие".into();
                            }
                        }
                    }
                }
            }
            response=responses_rx.recv()=>{
                if let Some((generation,command,result))=response {app.complete_epoch(generation,&command,result);}
                else {return Err(io::Error::other("Обработчик запросов остановлен"));}
            }
            event=events.recv()=>{
                let event=match event {
                    Ok(Ok(event))=>event,
                    _=>return Err(io::Error::other("Поток Gateway прерван или события потеряны; перезапустите TUI")),
                };
                if matches!(event,Event::Ready(_)) {
                    // Новый READY заменяет сессию: не смешивать старый кэш и историю.
                    app.reset(core.state().await);
                    epoch.store(app.epoch(),Ordering::Relaxed);
                } else {
                    app.event(&event,now);
                    app.state=core.state().await;
                    app.refresh_destinations();
                }
            }
        }
    }
    Ok(())
}
