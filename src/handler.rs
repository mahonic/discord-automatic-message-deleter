use crate::deps::get_persistence_manager;
use crate::message_deletion::delete_messages_according_to_schedule;
use chrono::Duration;
use poise::async_trait;
use poise::serenity_prelude::EventHandler;
use serenity::all::{Context, GuildId, Ready};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::user_list_scan::scan_user_list;

pub struct UserListScanConfig {
    pub(crate) enabled: bool,
    pub(crate) scan_period: Duration,
}

pub struct Handler {
    pub(crate) is_loop_running: AtomicBool,
    pub(crate) loop_period: Duration,
    pub(crate) user_list_scan_config: Option<UserListScanConfig>,
}

#[async_trait]
impl EventHandler for Handler {
    // We use the cache_ready event just in case some cache operation is required in whatever use
    // case you have for this.
    async fn cache_ready(&self, ctx: Context, _guilds: Vec<GuildId>) {
        println!("Cache built successfully!");
        println!("Present on following guilds");
        for guild_id in _guilds {
            let guild = guild_id.to_guild_cached(&ctx.cache);
            if let Some(guild) = guild {
                println!("Guild: {} {}", guild_id, guild.name);
            } else {
                println!("Guild: {}", guild_id);
            }
        }

        // It's safe to clone Context, but Arc is cheaper for this use case.
        // Untested claim, just theoretically. :P


        // We need to check that the loop is not already running when this event triggers, as this
        // event triggers every time the bot enters or leaves a guild, along every time the ready
        // shard event triggers.
        //
        // An AtomicBool is used because it doesn't require a mutable reference to be changed, as
        // we don't have one due to self being an immutable reference.
        if !self.is_loop_running.load(Ordering::Relaxed) {
            // TODO could be replaced with something like AsyncTaskScheduler/Manager.start()
            //  It could only be started once and it would be responsible for scheduling and running async tasks.
            //  Benefit would be that the logic would be in it's own dedicated code space.
            //  And it would be easier to maintain. But for just 2 tasks for now we can keep it as is.
            {
                let persistence_manager = get_persistence_manager(None);
                let loop_period = self.loop_period.clone();
                let ctx = Arc::new(ctx.clone());
                tokio::spawn(async move {
                    loop {
                        delete_messages_according_to_schedule(None, &persistence_manager, &ctx).await;
                        tokio::time::sleep(loop_period.to_std().unwrap()).await;
                    }
                });
            }
            match &self.user_list_scan_config {
                None => {}
                Some(user_list_scan_config) => {
                    if user_list_scan_config.enabled {
                        let persistence_manager = get_persistence_manager(None);
                        let loop_period = user_list_scan_config.scan_period.clone();
                        let ctx = Arc::new(ctx);
                        tokio::spawn(async move {
                            loop {
                                scan_user_list(&persistence_manager, ctx.clone()).await;
                                tokio::time::sleep(loop_period.to_std().unwrap()).await;
                            }
                        });
                    }
                }
            }
            self.is_loop_running.swap(true, Ordering::Relaxed);
        }
    }

    async fn ready(&self, _ctx: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);
        for guild in &ready.guilds {
            println!("I'm present on guild {}!", guild.id);
        }
    }
}
