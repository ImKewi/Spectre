use std::{pin::pin, time::Duration};

use tokio::time::timeout;
use tokio_util::task::TaskTracker;
use twilight_gateway::{
    CloseFrame, Event, EventTypeFlags, Shard, StreamExt, error::ReceiveMessageError,
};

use crate::{BotState, Result, events::handle_event};

const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn run(mut shard: Shard, state: BotState) -> Result<()> {
    let tasks = TaskTracker::new();
    let mut shutdown = pin!(shutdown_signal());
    let fatal = loop {
        tokio::select! {
            signal = &mut shutdown => {
                signal?;
                break false;
            }
            item = shard.next_event(EventTypeFlags::all()) => match item {
                Some(item) => dispatch(item, &state, &tasks),
                None => break true,
            },
        }
    };

    let drain = async {
        if !fatal {
            tracing::info!("shutdown signal received, closing gateway connection");
            shard.close(CloseFrame::NORMAL);
            while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
                if matches!(item, Ok(Event::GatewayClose(_))) {
                    break;
                }
                dispatch(item, &state, &tasks);
            }
        }
        tasks.close();
        tasks.wait().await;
    };
    if timeout(SHUTDOWN_TIMEOUT, drain).await.is_err() {
        tracing::warn!(
            unfinished = tasks.len(),
            "shutdown timed out, abandoning event handlers"
        );
    }

    if fatal {
        tracing::error!("gateway connection closed fatally");
        return Err("gateway connection closed fatally".into());
    }
    tracing::info!("shutdown complete");
    Ok(())
}

fn dispatch(
    item: std::result::Result<Event, ReceiveMessageError>,
    state: &BotState,
    tasks: &TaskTracker,
) {
    let event = match item {
        Ok(event) => event,
        Err(source) => {
            tracing::warn!(?source, "failed to receive event");
            return;
        }
    };
    let state = state.clone();
    tasks.spawn(async move {
        let kind = event.kind();
        if let Err(error) = handle_event(state, event).await {
            tracing::error!(?kind, %error, "event handler failed");
        }
    });
}

async fn shutdown_signal() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminate = signal(SignalKind::terminate())?;
        tokio::select! {
            result = tokio::signal::ctrl_c() => result,
            _ = terminate.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    tokio::signal::ctrl_c().await
}
