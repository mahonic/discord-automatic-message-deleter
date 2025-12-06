use serenity::all::{GuildId, Member};
use serenity::futures::StreamExt;
use serenity::prelude::Context;
use crate::persistence::Persistence;

const HARDCODED_SERVER_ID: u64 = 1149741057819549839;

pub async fn scan_user_list<P: AsRef<Persistence>, C:AsRef<Context>>(
    persistence_manager:P,
    context: C,
) {
    println!("Scanning user list...");
    let persistence_manager = persistence_manager.as_ref();
    let context = context.as_ref();

    let server_id = GuildId::from(HARDCODED_SERVER_ID);
    let mut members: Vec<Member> = Vec::new();

    let mut guild_members_iter = server_id.members_iter(&context).boxed();
    while let Some(result) = guild_members_iter.next().await {
        match result {
            Err(why) => eprintln!("Error while fetching user lists from guild {}: {}", &server_id, why),
            Ok(member) => {

            }
        }
    }
}