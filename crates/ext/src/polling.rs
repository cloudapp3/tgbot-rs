//! Long-polling driver (`getUpdates`) feeding a bounded [`Dispatcher`].

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::time::Duration;

use tgbot_rs::Error;
use tgbot_rs::methods::GetUpdatesParams;

use crate::codec::call_get_updates_arc;
use crate::context::UpdateKind;
use crate::dispatcher::Dispatcher;
use crate::router::Application;

/// Configuration for [`run_polling`].
#[derive(Debug, Clone)]
pub struct PollingOptions {
    pub allowed_updates: Option<Vec<String>>,
    pub poll_timeout_secs: i64,
    pub limit: i64,
    pub drop_pending_updates: bool,
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
    pub shutdown_grace: Duration,
}

impl Default for PollingOptions {
    fn default() -> Self {
        Self {
            allowed_updates: None,
            poll_timeout_secs: 25,
            limit: 100,
            drop_pending_updates: false,
            initial_backoff: Duration::from_millis(250),
            max_backoff: Duration::from_secs(15),
            shutdown_grace: Duration::from_secs(10),
        }
    }
}

impl PollingOptions {
    pub fn with_allowed_kinds(mut self, kinds: &[UpdateKind]) -> Self {
        self.allowed_updates = Some(kinds.iter().map(|k| k.as_str().to_owned()).collect());
        self
    }

    pub fn with_poll_timeout_secs(mut self, secs: i64) -> Self {
        self.poll_timeout_secs = secs.max(0);
        self
    }

    pub fn with_drop_pending_updates(mut self, drop_pending: bool) -> Self {
        self.drop_pending_updates = drop_pending;
        self
    }
}

/// Run a `getUpdates` long-polling loop until `shutdown` resolves, dispatching
/// updates through a bounded [`Dispatcher`] and draining workers before returning.
pub async fn run_polling<S>(
    app: Arc<Application>,
    options: PollingOptions,
    shutdown: S,
) -> Result<(), Error>
where
    S: Future<Output = ()> + Send,
{
    let dispatcher = Dispatcher::new(app.clone());
    let mut shutdown = pin!(shutdown);
    let mut offset: Option<i64> = None;
    let mut backoff = options.initial_backoff.max(Duration::from_millis(20));

    if options.drop_pending_updates {
        let mut flush_params = GetUpdatesParams::new().offset(-1).limit(1).timeout(0);
        if let Some(ref allowed) = options.allowed_updates {
            flush_params = flush_params.allowed_updates(allowed.clone());
        }
        if let Ok(last) = call_get_updates_arc(app.bot(), &flush_params).await
            && let Some(item) = last.last()
        {
            offset = Some(item.update_id + 1);
        }
    }

    loop {
        let mut params = GetUpdatesParams::new()
            .limit(options.limit.clamp(1, 100))
            .timeout(options.poll_timeout_secs);
        if let Some(next_offset) = offset {
            params = params.offset(next_offset);
        }
        if let Some(ref allowed) = options.allowed_updates {
            params = params.allowed_updates(allowed.clone());
        }

        let poll_res = tokio::select! {
            biased;
            _ = &mut shutdown => {
                break;
            }
            res = call_get_updates_arc(app.bot(), &params) => res,
        };

        match poll_res {
            Ok(updates) => {
                backoff = options.initial_backoff.max(Duration::from_millis(20));
                if updates.is_empty() {
                    tokio::task::yield_now().await;
                    continue;
                }
                for arc_update in updates {
                    offset = Some(arc_update.update_id + 1);
                    tokio::select! {
                        biased;
                        _ = &mut shutdown => {
                            let _ = dispatcher.shutdown(options.shutdown_grace).await;
                            return Ok(());
                        }
                        enq = dispatcher.enqueue(arc_update) => {
                            if enq.is_err() {
                                let _ = dispatcher.shutdown(options.shutdown_grace).await;
                                return Ok(());
                            }
                        }
                    }
                }
                tokio::task::yield_now().await;
            }
            Err(err) => {
                if let Error::Api { code, .. } = &err
                    && (*code == 401 || *code == 404)
                {
                    let _ = dispatcher.shutdown(options.shutdown_grace).await;
                    return Err(err);
                }

                let sleep_dur = err
                    .retry_after()
                    .unwrap_or(backoff)
                    .min(options.max_backoff.max(Duration::from_secs(1)));
                app.report_error(
                    None,
                    &format!("polling getUpdates failed (backing off {sleep_dur:?}): {err}"),
                );

                tokio::select! {
                    biased;
                    _ = &mut shutdown => {
                        break;
                    }
                    _ = tokio::time::sleep(sleep_dur) => {}
                }
                backoff = (backoff * 2).min(options.max_backoff);
            }
        }
    }

    let _ = dispatcher.shutdown(options.shutdown_grace).await;
    Ok(())
}
