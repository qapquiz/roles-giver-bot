use dotenv::dotenv;
use std::{env, sync::Arc};

use serenity::{
    Client,
    all::{Context, EventHandler, GatewayIntents, MessageId, Reaction, ReactionType, RoleId},
    async_trait,
};

struct EnviromentVar {
    discord_token: String,
    verify_message_id: MessageId,
    verify_role_id: RoleId,
}

struct Handler {
    env_var: Arc<EnviromentVar>,
}

#[async_trait]
impl EventHandler for Handler {
    async fn reaction_add(&self, ctx: Context, add_reaction: Reaction) {
        let is_check_emoji =
            matches!(&add_reaction.emoji, ReactionType::Unicode(emoji) if emoji == "✅");

        if add_reaction.message_id == self.env_var.verify_message_id && is_check_emoji {
            if let Some(member) = add_reaction.member {
                if let Err(why) = member
                    .add_role(&ctx.http, self.env_var.verify_role_id)
                    .await
                {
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

    let env_var = Arc::new(EnviromentVar {
        discord_token: env::var("DISCORD_TOKEN").expect("Expected a token in the environment"),
        verify_message_id: MessageId::new(
            env::var("VERIFY_MESSAGE_ID")
                .expect("Expected a VERIFY_MESSAGE_ID env")
                .parse::<u64>()
                .expect("Expected VERIFY_MESSAGE_ID to be u64"),
        ),
        verify_role_id: RoleId::new(
            env::var("VERIFY_ROLE_ID")
                .expect("Expected a VERIFY_ROLE_ID env")
                .parse::<u64>()
                .expect("Expected VERIFY_ROLE_ID to be u64"),
        ),
    });

    let intents = GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::GUILD_MESSAGE_REACTIONS
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client = Client::builder(&env_var.discord_token, intents)
        .event_handler(Handler { env_var })
        .await
        .expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
