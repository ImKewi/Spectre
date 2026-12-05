use futures_util::stream::StreamExt;
use twilight_model::{
    application::interaction::{Interaction, InteractionContextType},
    channel::message::{Component, MessageFlags, component::ButtonStyle},
    guild::Permissions,
    http::interaction::InteractionResponse,
    oauth::ApplicationIntegrationType,
};
use twilight_util::builder::{
    interaction_response::ChannelMessageBuilder,
    message::{
        ActionRowBuilder, ButtonBuilder, ContainerBuilder, SectionBuilder, SeparatorBuilder,
        TextDisplayBuilder, ThumbnailBuilder,
    },
};

use crate::{
    Result,
    commands::{
        ApplicationCommandContext, ChatInputCommand, CommandInstallationType, CommandItem,
        LazyCommandItem,
    },
    data::{GuildModel, GuildSettings, fetch_guild},
};
use std::sync::LazyLock;

pub static GLOBAL_COMMAND: LazyCommandItem = LazyLock::new(|| CommandItem {
    internal_command_id: "settings",
    installation: &[CommandInstallationType::GlobalGuildInstall],
    chat_input: Some(ChatInputCommand {
        name: "settings",
        description: "Handle settings for the application",
        default_member_permissions: Permissions::ADMINISTRATOR,
        integration_types: &[ApplicationIntegrationType::GuildInstall],
        contexts: &[InteractionContextType::Guild],
        execute: |context| {
            Box::pin(async move {
                run(context).await?;
                Ok(())
            })
        },
        ..Default::default()
    }),
    ..Default::default()
});

struct SettingsCategory {
    name: &'static str,
    desciption: &'static str,
    feature: Option<&'static str>,
    settings: &'static [Setting],
}

struct Setting {
    key: &'static str,
    formatter: fn(serde_json::Value) -> String,
    name: &'static str,
    description: &'static str,
    feature: Option<&'static str>,
}

static SETTINGS: &[SettingsCategory] = &[SettingsCategory {
    name: "Overview",
    desciption: "General settings for the app",
    feature: None,
    settings: &[
        Setting {
            key: "manager_users",
            formatter: |value| {
                let value: Option<Vec<i64>> = serde_json::from_value(value).ok();
                match value {
                    Some(ids) => {
                        let mut result = String::new();
                        for id in ids {
                            if !result.is_empty() {
                                result.push_str(", ");
                            }
                            result.push_str(&format!("<@{}>", id));
                        }
                        if result.is_empty() {
                            "None".to_string()
                        } else {
                            result
                        }
                    }
                    None => "None".to_string(),
                }
            },
            name: "Managers",
            description: "Users that can manage settings",
            feature: None,
        },
        Setting {
            key: "manager_roles",
            formatter: |value| {
                let value: Option<Vec<i64>> = serde_json::from_value(value).ok();
                match value {
                    Some(ids) => {
                        let mut result = String::new();
                        for id in ids {
                            if !result.is_empty() {
                                result.push_str(", ");
                            }
                            result.push_str(&format!("<@&{}>", id));
                        }
                        if result.is_empty() {
                            "None".to_string()
                        } else {
                            result
                        }
                    }
                    None => "None".to_string(),
                }
            },
            name: "Managers",
            description: "Roles that can manage settings",
            feature: None,
        },
    ],
}];

struct Page {
    category: &'static SettingsCategory,
    sections: Vec<&'static Setting>,
}

fn build_pages(features: &[String]) -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();

    for category in SETTINGS {
        if !category
            .feature
            .is_none_or(|f| features.iter().any(|x| x == f))
        {
            continue;
        }
        let mut cost = 0;
        let mut sections: Vec<&'static Setting> = Vec::new();

        for setting in category.settings {
            if !setting
                .feature
                .is_none_or(|f| features.iter().any(|x| x == f))
            {
                continue;
            }
            if (cost + 3) > 30 {
                if !sections.is_empty() {
                    pages.push(Page {
                        category,
                        sections: std::mem::replace(&mut sections, Vec::new()),
                    });
                }
                cost = 0;
            }
            cost += 3;
            sections.push(setting);
        }

        if !sections.is_empty() {
            pages.push(Page { category, sections });
        }
    }
    pages
}

fn render_navigation(page: usize, total: usize, able_to_return: bool) -> ActionRowBuilder {
    let mut disable_left_double = false;
    let mut disable_left = false;
    let mut disable_right = false;
    let mut disable_right_double = false;
    if page <= 1 {
        disable_left_double = true;
        disable_left = true;
    }
    if page >= total {
        disable_right = true;
        disable_right_double = true;
    }
    ActionRowBuilder::new()
        .component(
            ButtonBuilder::new(ButtonStyle::Secondary)
                .custom_id("$<<")
                .label("<<")
                .disabled(disable_left_double)
                .build(),
        )
        .component(
            ButtonBuilder::new(ButtonStyle::Secondary)
                .custom_id("$<")
                .label("<")
                .disabled(disable_left)
                .build(),
        )
        .component(
            ButtonBuilder::new(ButtonStyle::Secondary)
                .custom_id("$return")
                .label("Return")
                .disabled(!able_to_return)
                .build(),
        )
        .component(
            ButtonBuilder::new(ButtonStyle::Secondary)
                .custom_id("$>>")
                .label(">>")
                .disabled(disable_right)
                .build(),
        )
        .component(
            ButtonBuilder::new(ButtonStyle::Secondary)
                .custom_id("$>")
                .label(">")
                .disabled(disable_right_double)
                .build(),
        )
}

async fn build_response(
    ctx: &ApplicationCommandContext,
    page_number: usize,
    pages: &[Page],
) -> Result<InteractionResponse> {
    let Some(guild_id) = ctx.interaction.guild_id.as_ref() else {
        return Err("This command is only avaiable in guilds".into());
    };
    let mut builder = ChannelMessageBuilder::new().flags(MessageFlags::IS_COMPONENTS_V2);
    let Some(page) = pages.get(page_number - 1) else {
        return Err("Missing that page".into());
    };
    let header = format!(
        "## Server Settings\n### {}\n{}",
        page.category.name, page.category.desciption
    );
    let mut container = ContainerBuilder::new()
        .component(TextDisplayBuilder::new(header).build())
        .component(SeparatorBuilder::new().divider(true).build());

    // Render settings
    for setting in page.sections.clone() {
        let settings = GuildSettings::fetch(&ctx.state.pool, guild_id.get() as i64).await?;
        let value = settings.get(setting.key);
        let value = match value {
            Some(value) => (setting.formatter)(value),
            None => String::from("None"),
        };
        let setting_header = format!("**{}**\n{}\n> {}", setting.name, setting.description, value);
        container = container
            .component(TextDisplayBuilder::new(setting_header).build())
            .component(
                ActionRowBuilder::new()
                    .component(
                        ButtonBuilder::new(ButtonStyle::Success)
                            .label("Modify")
                            .custom_id(format!("$modify:{}", setting.key))
                            .build(),
                    )
                    .build(),
            )
            .component(SeparatorBuilder::new().divider(true).build())
    }

    // Add navigation
    let navbar = render_navigation(page_number, pages.len(), false);
    builder = builder.components(vec![
        Component::Container(container.build()),
        Component::ActionRow(navbar.build()),
    ]);

    Ok(builder.build())
}

async fn run(context: ApplicationCommandContext) -> Result<()> {
    let Some(guild_id) = context.interaction.guild_id.as_ref() else {
        return Err("This command is only avaiable in guilds".into());
    };
    let guild_model = fetch_guild(context.state.pool.as_ref(), guild_id.get() as i64).await?;
    let pages = build_pages(&guild_model.features);
    let response = build_response(&context, 1, &pages).await?;

    let http_response = context.respond(&response).await?;
    let message_id = http_response
        .model()
        .await?
        .resource
        .ok_or("Missing resource")?
        .message
        .ok_or("Missing message")?
        .id;
    let user_id = context
        .interaction
        .author_id()
        .expect("Missing user_id for some reason");
    let standby = context.state.standby.clone();

    let mut components = standby
        .wait_for_component_stream(message_id, move |event: &Interaction| {
            event.author_id() == Some(user_id)
        });

    while let Some(interaction) = components.next().await {
        // Handle interaction
    }

    // Start loop bascially five minutes expiry
    Ok(())
}
