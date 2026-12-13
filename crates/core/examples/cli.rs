use dc_core::{DiscordCore, Event, Snowflake, Token};
use std::{env, error::Error, io};
use tokio::time::{Duration, timeout};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let token = Token::new(
        env::var("DISCORD_TOKEN")
            .map_err(|_| io::Error::other("set DISCORD_TOKEN in the environment"))?,
    );
    let args: Vec<String> = env::args().skip(1).collect();
    let destination = match args.as_slice() {
        [] => None,
        [channel, content] => Some((Snowflake(channel.parse()?), content.as_str())),
        _ => return Err(io::Error::other("usage: cli [channel_id content]").into()),
    };
    let core = DiscordCore::login(token).await?;
    for guild in core.state().await.guilds.values() {
        println!("{} {}", guild.id, guild.name);
    }
    let mut events = core.subscribe();
    if let Some((channel, content)) = destination {
        let sent = core.http().send_message(channel, content).await?;
        println!("Sent message {}", sent.id);
        timeout(Duration::from_secs(30), async {
            loop {
                if let Event::MessageCreate(message) = events.recv().await??
                    && message.id == sent.id
                {
                    println!("Received MESSAGE_CREATE for {}", message.id);
                    break;
                }
            }
            Ok::<_, Box<dyn Error>>(())
        })
        .await??;
    } else {
        loop {
            tokio::select! {
                _ = tokio::signal::ctrl_c() => break,
                event = events.recv() => {
                    match event?? {
                        Event::MessageCreate(message) => println!("MESSAGE_CREATE {} in {}", message.id, message.channel_id),
                        Event::Ready(_) => println!("READY"),
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(())
}
