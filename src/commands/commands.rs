use twilight_model::{
    application::interaction::InteractionContextType, guild::Permissions,
    oauth::ApplicationIntegrationType,
};

use crate::commands::{ChatInputCommand, CommandInstallationType, CommandItem, LazyCommandItem};
use std::sync::LazyLock;

pub static GLOBAL_COMMAND: LazyCommandItem = LazyLock::new(|| CommandItem {
    internal_command_id: "commands_registry",
    installation: &[CommandInstallationType::GlobalGuildInstall],
    chat_input: Some(ChatInputCommand {
        name: "commands",
        description: "Handle the bot commands",
        default_member_permissions: Permissions::ADMINISTRATOR,
        integration_types: &[ApplicationIntegrationType::GuildInstall],
        contexts: &[InteractionContextType::Guild, InteractionContextType::BotDm],
        execute: |context| {
            Box::pin(async move {
                context
                    .respond_with_text("opens a menu that handles the commands!")
                    .await?;
                Ok(())
            })
        },
        ..Default::default()
    }),
    ..Default::default()
});
