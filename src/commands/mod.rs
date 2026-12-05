mod commands;
mod ping;
mod settings;

use std::{collections::HashMap, sync::LazyLock};
use twilight_http::Response;
use twilight_model::{
    application::{
        command::{Command, CommandOption, CommandType},
        interaction::{
            InteractionContextType, InteractionData, InteractionType,
            callback::InteractionCallbackResponse,
        },
    },
    gateway::payload::incoming::InteractionCreate,
    guild::Permissions,
    http::interaction::InteractionResponse,
    oauth::ApplicationIntegrationType,
};
use twilight_util::builder::{
    command::CommandBuilder, interaction_response::ChannelMessageBuilder,
};

use crate::{BotState, Result};

#[allow(dead_code)]
pub type PinBoxFuture<'alive, T> = std::pin::Pin<Box<dyn Future<Output = T> + Send + 'alive>>;
#[allow(dead_code)]
pub type ExecuteResult<'alive> = PinBoxFuture<'alive, Result<()>>;

pub static GLOBALLY_REGISTERED: LazyCommandItems = LazyLock::new(|| {
    HashMap::from([
        (
            ping::GLOBAL_COMMAND.internal_command_id,
            &*ping::GLOBAL_COMMAND,
        ),
        (
            commands::GLOBAL_COMMAND.internal_command_id,
            &*commands::GLOBAL_COMMAND,
        ),
        (
            settings::GLOBAL_COMMAND.internal_command_id,
            &*settings::GLOBAL_COMMAND,
        ),
    ])
});

pub static GUILD_REGISTERED: LazyCommandItems = LazyLock::new(|| HashMap::from([]));

pub type LazyCommandItem = LazyLock<CommandItem>;
pub type LazyCommandItems = LazyLock<HashMap<&'static str, &'static CommandItem>>;
pub type CommandExecuteFunction = fn(ApplicationCommandContext) -> ExecuteResult<'static>;

pub enum CommandInstallationType {
    GlobalUserInstall,
    GlobalGuildInstall,
    GuildInstall,
}

#[allow(dead_code)]
pub struct CommandItem {
    #[allow(dead_code)]
    pub internal_command_id: &'static str,
    #[allow(dead_code)]
    pub features: &'static [&'static str],
    #[allow(dead_code)]
    pub installation: &'static [CommandInstallationType],
    #[allow(dead_code)]
    pub chat_input: Option<ChatInputCommand>,
    #[allow(dead_code)]
    pub user: Option<UserCommand>,
    #[allow(dead_code)]
    pub message: Option<MessageCommand>,
}

impl Default for CommandItem {
    fn default() -> Self {
        Self {
            internal_command_id: "",
            features: &[],
            installation: &[],
            chat_input: None,
            user: None,
            message: None,
        }
    }
}

impl CommandItem {
    pub fn execute_for(&self, kind: CommandType) -> Option<CommandExecuteFunction> {
        match kind {
            CommandType::ChatInput => self.chat_input.as_ref().map(|c| c.execute),
            CommandType::User => self.user.as_ref().map(|c| c.execute),
            CommandType::Message => self.message.as_ref().map(|c| c.execute),
            _ => None,
        }
    }
}

fn not_implemented(_: ApplicationCommandContext) -> ExecuteResult<'static> {
    Box::pin(async move { Err("Missing command implementation".into()) })
}

#[derive(Clone)]
#[allow(dead_code)]
pub enum CommandBuildType {
    #[allow(dead_code)]
    GuildInstallOnly,
    #[allow(dead_code)]
    UserInstallOnly,
    #[allow(dead_code)]
    BothInstalls,
}

pub struct ChatInputCommand {
    pub name: &'static str,
    pub description: &'static str,
    pub options: &'static [CommandOption],
    pub default_member_permissions: Permissions,
    pub nsfw: bool,
    pub integration_types: &'static [ApplicationIntegrationType],
    pub contexts: &'static [InteractionContextType],
    pub execute: CommandExecuteFunction,
}

impl Default for ChatInputCommand {
    fn default() -> Self {
        Self {
            name: "",
            description: "",
            options: &[],
            default_member_permissions: Permissions::empty(),
            nsfw: false,
            integration_types: &[ApplicationIntegrationType::GuildInstall],
            contexts: &[InteractionContextType::Guild],
            execute: not_implemented,
        }
    }
}

impl ChatInputCommand {
    pub fn build(&self, command_build_type: Option<CommandBuildType>) -> Command {
        let mut builder = CommandBuilder::new(self.name, self.description, CommandType::ChatInput);
        for option in self.options.iter().cloned() {
            builder = builder.option(option);
        }
        builder = builder.default_member_permissions(self.default_member_permissions);
        builder = builder.nsfw(self.nsfw);
        if let Some(build_type) = command_build_type {
            match build_type {
                CommandBuildType::GuildInstallOnly => {
                    builder =
                        builder.integration_types(vec![ApplicationIntegrationType::GuildInstall])
                }
                CommandBuildType::UserInstallOnly => {
                    builder =
                        builder.integration_types(vec![ApplicationIntegrationType::UserInstall])
                }
                CommandBuildType::BothInstalls => {
                    builder = builder.integration_types(vec![
                        ApplicationIntegrationType::GuildInstall,
                        ApplicationIntegrationType::UserInstall,
                    ])
                }
            }
        } else {
            builder = builder.integration_types(self.integration_types.iter().copied());
        }
        builder = builder.contexts(self.contexts.iter().copied());
        builder.build()
    }
}

pub struct UserCommand {
    pub name: &'static str,
    pub default_member_permissions: Permissions,
    pub nsfw: bool,
    pub integration_types: &'static [ApplicationIntegrationType],
    pub contexts: &'static [InteractionContextType],
    pub execute: CommandExecuteFunction,
}

impl Default for UserCommand {
    fn default() -> Self {
        Self {
            name: "",
            default_member_permissions: Permissions::empty(),
            nsfw: false,
            integration_types: &[ApplicationIntegrationType::GuildInstall],
            contexts: &[InteractionContextType::Guild],
            execute: not_implemented,
        }
    }
}

impl UserCommand {
    pub fn build(&self, command_build_type: Option<CommandBuildType>) -> Command {
        let mut builder = CommandBuilder::new(self.name, "", CommandType::User);
        builder = builder.default_member_permissions(self.default_member_permissions);
        builder = builder.nsfw(self.nsfw);
        if let Some(build_type) = command_build_type {
            match build_type {
                CommandBuildType::GuildInstallOnly => {
                    builder =
                        builder.integration_types(vec![ApplicationIntegrationType::GuildInstall])
                }
                CommandBuildType::UserInstallOnly => {
                    builder =
                        builder.integration_types(vec![ApplicationIntegrationType::UserInstall])
                }
                CommandBuildType::BothInstalls => {
                    builder = builder.integration_types(vec![
                        ApplicationIntegrationType::GuildInstall,
                        ApplicationIntegrationType::UserInstall,
                    ])
                }
            }
        } else {
            builder = builder.integration_types(self.integration_types.iter().copied());
        }
        builder = builder.contexts(self.contexts.iter().copied());
        builder.build()
    }
}

pub struct MessageCommand {
    pub name: &'static str,
    pub default_member_permissions: Permissions,
    pub nsfw: bool,
    pub integration_types: &'static [ApplicationIntegrationType],
    pub contexts: &'static [InteractionContextType],
    pub execute: CommandExecuteFunction,
}

impl Default for MessageCommand {
    fn default() -> Self {
        Self {
            name: "",
            default_member_permissions: Permissions::empty(),
            nsfw: false,
            integration_types: &[ApplicationIntegrationType::GuildInstall],
            contexts: &[InteractionContextType::Guild],
            execute: not_implemented,
        }
    }
}

impl MessageCommand {
    pub fn build(&self, command_build_type: Option<CommandBuildType>) -> Command {
        let mut builder = CommandBuilder::new(self.name, "", CommandType::Message);
        builder = builder.default_member_permissions(self.default_member_permissions);
        builder = builder.nsfw(self.nsfw);
        if let Some(build_type) = command_build_type {
            match build_type {
                CommandBuildType::GuildInstallOnly => {
                    builder =
                        builder.integration_types(vec![ApplicationIntegrationType::GuildInstall])
                }
                CommandBuildType::UserInstallOnly => {
                    builder =
                        builder.integration_types(vec![ApplicationIntegrationType::UserInstall])
                }
                CommandBuildType::BothInstalls => {
                    builder = builder.integration_types(vec![
                        ApplicationIntegrationType::GuildInstall,
                        ApplicationIntegrationType::UserInstall,
                    ])
                }
            }
        } else {
            builder = builder.integration_types(self.integration_types.iter().copied());
        }
        builder = builder.contexts(self.contexts.iter().copied());
        builder.build()
    }
}

pub struct ApplicationCommandContext {
    pub state: BotState,
    pub interaction: InteractionCreate,
}

impl ApplicationCommandContext {
    pub async fn respond(
        &self,
        response: &InteractionResponse,
    ) -> Result<Response<InteractionCallbackResponse>> {
        let response = self
            .state
            .http
            .interaction(*self.state.application_id)
            .create_response(self.interaction.id, &self.interaction.token, response)
            .with_response()
            .await?;

        Ok(response)
    }

    pub async fn respond_with_text(&self, text: impl Into<String>) -> Result<()> {
        self.respond(&ChannelMessageBuilder::new().content(text).build())
            .await?;
        Ok(())
    }
}

pub async fn handle_application_command(
    state: BotState,
    interaction: Box<InteractionCreate>,
) -> Result<()> {
    match &interaction.kind {
        InteractionType::ApplicationCommand => {
            let Some(InteractionData::ApplicationCommand(command)) = &interaction.data else {
                return Ok(());
            };

            let key = match &command.kind {
                CommandType::ChatInput => format!("chatinput-{}", command.name),
                CommandType::User => format!("user-{}", command.name),
                CommandType::Message => format!("message-{}", command.name),
                _ => return Ok(()),
            };

            let Some(internal_command_id) = state.commands.get(&key) else {
                return Ok(());
            };
            let Some(item) = GLOBALLY_REGISTERED.get(internal_command_id.as_str()) else {
                return Ok(());
            };
            let Some(execute) = item.execute_for(command.kind) else {
                return Ok(());
            };

            let context = ApplicationCommandContext {
                state: state,
                interaction: *interaction.clone(),
            };

            if let Err(error) = execute(context).await {
                tracing::error!(
                    command = %command.name,
                    kind = ?command.kind,
                    guild_id = ?interaction.guild_id,
                    user_id = ?interaction.author_id(),
                    %error,
                    "command failed"
                );
            }
        }
        _ => return Ok(()),
    };

    Ok(())
}
