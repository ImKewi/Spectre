use twilight_model::{
    application::interaction::InteractionContextType, guild::Permissions,
    oauth::ApplicationIntegrationType,
};

use crate::commands::{ChatInputCommand, CommandItem, LazyCommandItem};
use std::sync::LazyLock;

pub static GLOBAL_COMMAND: LazyCommandItem = LazyLock::new(|| CommandItem {
    internal_command_id: "ping",
    features: &["GUILD"],
    chat_input: Some(ChatInputCommand {
        name: "ping",
        description: "ping",
        default_member_permissions: Permissions::empty(),
        integration_types: &[ApplicationIntegrationType::GuildInstall],
        contexts: &[InteractionContextType::Guild],
        execute: |context| {
            Box::pin(async move {
                context.respond_with_text("pong!").await?;
                Ok(())
            })
        },
        ..Default::default()
    }),
    ..Default::default()
});
