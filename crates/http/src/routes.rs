use dc_types::Snowflake;
pub(crate) const CURRENT_USER: &str = "/users/@me";
pub(crate) const GUILDS: &str = "/users/@me/guilds?limit=200";
pub(crate) fn channels(guild: Snowflake) -> String {
    format!("/guilds/{guild}/channels")
}
pub(crate) fn messages(channel: Snowflake) -> String {
    format!("/channels/{channel}/messages")
}
