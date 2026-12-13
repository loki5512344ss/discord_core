use dc_types::{Channel, Message, Snowflake};

#[test]
fn chat_models_preserve_partial_and_nullable_data() {
    use dc_types::{
        GuildMember, GuildMemberUpdate, GuildSettings, PinnedMessages, Relationship, UserProfile,
    };
    use serde_json::json;
    let member: GuildMember = serde_json::from_value(
        json!({"user":{"id":"2","username":"peer"},"roles":["4"],"nick":null}),
    )
    .unwrap();
    assert_eq!(member.roles, vec![Snowflake(4)]);
    let update: GuildMemberUpdate =
        serde_json::from_value(json!({"guild_id":"10","user":{"id":"2"},"nick":null})).unwrap();
    assert_eq!(update.nick, Some(None));
    assert_eq!(update.roles, None);
    assert_eq!(serde_json::to_value(update).unwrap()["nick"], json!(null));
    let r: Relationship = serde_json::from_value(json!({"id":"2","type":99})).unwrap();
    assert_eq!(r.kind, 99);
    let profile: UserProfile = serde_json::from_value(
        json!({"user":{"id":"2","username":"peer"},"user_profile":{"bio":"bio","pronouns":"they"}}),
    )
    .unwrap();
    assert_eq!(
        profile.user_profile.unwrap().pronouns.as_deref(),
        Some("they")
    );
    let pins:PinnedMessages=serde_json::from_value(json!({"items":[{"pinned_at":"now","message":{"id":"30","channel_id":"20","author":{"id":"2","username":"peer"},"pinned":true,"message_reference":{"message_id":"29"}}}],"has_more":true})).unwrap();
    assert!(pins.items[0].message.pinned);
    assert_eq!(
        pins.items[0]
            .message
            .message_reference
            .as_ref()
            .unwrap()
            .message_id,
        Some(Snowflake(29))
    );
    let settings:GuildSettings=serde_json::from_value(json!({"guild_id":null,"muted":true,"channel_overrides":[{"channel_id":"20","muted":false}]})).unwrap();
    assert_eq!(settings.guild_id, None);
    assert_eq!(settings.channel_overrides[0].muted, Some(false));
}

#[test]
fn dm_thread_and_search_models_preserve_payloads() {
    let dm: Channel = serde_json::from_value(serde_json::json!({
        "id":"20","type":1,"recipients":[{"id":"2","username":"peer"}],"last_message_id":"30"
    }))
    .unwrap();
    assert_eq!(dm.recipients[0].id, Snowflake(2));
    assert_eq!(dm.last_message_id, Some(Snowflake(30)));
    let thread: Channel = serde_json::from_value(serde_json::json!({
        "id":"21","type":11,"parent_id":"20","owner_id":"2",
        "thread_metadata":{"archived":false,"auto_archive_duration":60,"archive_timestamp":"now","locked":false}
    })).unwrap();
    assert_eq!(thread.parent_id, Some(Snowflake(20)));
    assert!(!thread.thread_metadata.unwrap().archived);
    let result: dc_types::SearchResult = serde_json::from_value(serde_json::json!({
        "total_results":1,"analytics_id":"synthetic","messages":[[{
            "id":"30","channel_id":"20","author":{"id":"2","username":"peer"},"hit":true,
            "attachments":[{"id":"40","filename":"a.txt","size":3,"url":"https://example.invalid/a","proxy_url":"https://example.invalid/p"}],
            "reactions":[{"count":2,"me":true,"emoji":{"id":null,"name":"👍"},"count_details":{"normal":1,"burst":1},"me_burst":false}]
        }]]
    })).unwrap();
    assert_eq!(result.total_results, 1);
    assert_eq!(result.messages[0][0].attachments[0].size, 3);
    assert_eq!(result.messages[0][0].reactions[0].count_details.normal, 1);
    assert_eq!(result.messages[0][0].hit, Some(true));
}

#[test]
fn snowflake_from_json_string() {
    let id: Snowflake = serde_json::from_str("\"18446744073709551615\"").unwrap();
    assert_eq!(id.0, u64::MAX);
    assert_eq!(
        serde_json::to_string(&id).unwrap(),
        "\"18446744073709551615\""
    );
    for bad in ["\"-1\"", "\"18446744073709551616\"", "1.5", "null"] {
        assert!(serde_json::from_str::<Snowflake>(bad).is_err());
    }
}

#[test]
fn message_ignores_unknown_fields() {
    let message: Message = serde_json::from_str(include_str!("fixtures/message.json")).unwrap();
    assert_eq!(message.id, Snowflake(30));
    assert_eq!(message.author.username, "synthetic");
    assert_eq!(message.content, "hello");
}

#[test]
fn unknown_channel_type_is_kept() {
    let channel: Channel =
        serde_json::from_str(r#"{"id":"20","type":9876,"future":true}"#).unwrap();
    assert_eq!(channel.kind, 9876);
    assert_eq!(serde_json::to_value(channel).unwrap()["type"], 9876);
}
