use twilight_gateway::{Event, EventTypeFlags, Shard, StreamExt};
use twilight_model::{application::interaction::InteractionData, channel::message::MessageFlags};
use twilight_util::builder::interaction_response::ChannelMessageBuilder;

use crate::{BotState, Result, events::handle_event};

pub async fn run(mut shard: Shard, state: BotState) -> Result<()> {
    while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
        let event = match item {
            Ok(event) => event,
            Err(source) => {
                tracing::warn!(?source, "failed to receive event");
                continue;
            }
        };
        let state = state.clone();
        if let Err(_) = process_standby(&state, &event).await {
            continue;
        }
        tokio::spawn(async move {
            let kind = event.kind();
            if let Err(error) = handle_event(state, event).await {
                tracing::error!(?kind, %error, "event handler failed");
            }
        });
    }
    tracing::error!("gateway connection closed fatally");
    Err("gateway connection closed fatally".into())
}

async fn process_standby(state: &BotState, event: &Event) -> Result<()> {
    let results = state.standby.process(&event);

    if results.matched() != 0 {
        return Ok(());
    }

    let Event::InteractionCreate(interaction) = &event else {
        return Ok(());
    };

    let Some(InteractionData::MessageComponent(component)) = interaction.data.as_ref() else {
        return Ok(());
    };

    if !component.custom_id.starts_with('$') {
        return Ok(());
    }

    let response = ChannelMessageBuilder::new()
        .content("This item has expired or you cannot use it")
        .flags(MessageFlags::EPHEMERAL)
        .build();

    state
        .http
        .interaction(*state.application_id)
        .create_response(interaction.id, &interaction.token, &response)
        .await?;

    Err("claimed interaction".into())
}
