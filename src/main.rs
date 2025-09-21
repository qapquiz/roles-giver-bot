use dotenv::dotenv;
use std::env;

use serenity::{
    all::{Context, EventHandler, GatewayIntents, MessageId, Reaction, ReactionType, RoleId}, async_trait, Client
};

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn reaction_add(&self, ctx: Context, add_reaction: Reaction) {
        let expected_message_id: MessageId = env::var("VERIFY_MESSAGE_ID")
            .expect("Expected a VERIFY_MESSAGE_ID env")
            .parse::<u64>()
            .expect("Expected VERIFY_MESSAGE_ID to be u64")
            .into();

        let verify_role_id: RoleId = env::var("VERIFY_ROLE_ID")
            .expect("Expected a VERIFY_ROLE_ID env")
            .parse::<u64>()
            .expect("Expected VERIFY_ROLE_ID to be u64")
            .into();

        let is_check_emoji = matches!(&add_reaction.emoji, ReactionType::Unicode(emoji) if emoji == "✅");

        if add_reaction.message_id == expected_message_id
            && is_check_emoji
        {
            if let Some(member) = add_reaction.member {
                if let Err(why) = member.add_role(&ctx.http, verify_role_id).await {
                    println!("Error add verify role {why:?}");
                }

                println!("VERIFIED {}", member.user.name);
            }
        }
    }
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");

    let intents = GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MESSAGE_REACTIONS
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client = Client::builder(token, intents)
        .event_handler(Handler)
        .await
        .expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
