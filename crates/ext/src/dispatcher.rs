//! Bounded asynchronous update dispatcher with backpressure and panic isolation.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use tgbot_rs::types::Update;
use tokio::sync::{mpsc, oneshot};
use tokio::task::{JoinHandle, JoinSet};

use crate::router::Application;

/// Failure returned when submitting an [`Update`] to a [`Dispatcher`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnqueueError {
    /// The bounded queue is full (caller should back off or return HTTP 503).
    Full,
    /// The dispatcher is shutting down and no longer accepts updates.
    Closed,
}

impl std::fmt::Display for EnqueueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Full => f.write_str("dispatcher update queue is full"),
            Self::Closed => f.write_str("dispatcher update queue is closed"),
        }
    }
}

impl std::error::Error for EnqueueError {}

/// Bounded worker pool processing queued [`Update`] items concurrently up to
/// `Application::max_concurrent_updates()`.
pub struct Dispatcher {
    app: Arc<Application>,
    tx: mpsc::Sender<Arc<Update>>,
    closed: Arc<AtomicBool>,
    in_flight: Arc<AtomicUsize>,
    cancel_workers: oneshot::Sender<()>,
    coordinator: JoinHandle<()>,
}

impl Dispatcher {
    /// Spawn a new bounded [`Dispatcher`] around `app`.
    pub fn new(app: Arc<Application>) -> Self {
        let queue_size = app.queue_size().max(1);
        let max_workers = app.max_concurrent_updates().max(1);
        let (tx, mut rx) = mpsc::channel::<Arc<Update>>(queue_size);
        let closed = Arc::new(AtomicBool::new(false));
        let in_flight = Arc::new(AtomicUsize::new(0));
        let (cancel_workers, mut cancel) = oneshot::channel();
        let loop_app = app.clone();
        let loop_in_flight = in_flight.clone();
        let loop_closed = closed.clone();

        let coordinator = tokio::spawn(async move {
            let mut workers = JoinSet::new();
            let mut queue_open = true;
            while queue_open || !workers.is_empty() {
                tokio::select! {
                    biased;
                    _ = &mut cancel => {
                        workers.shutdown().await;
                        loop_in_flight.store(0, Ordering::SeqCst);
                        break;
                    }
                    Some(result) = workers.join_next(), if !workers.is_empty() => {
                        loop_in_flight.fetch_sub(1, Ordering::SeqCst);
                        if result.is_err() {
                            loop_app.report_error(None, "dispatcher worker panicked");
                        }
                    }
                    item = rx.recv(), if queue_open && workers.len() < max_workers => {
                        if let Some(update) = item {
                            let worker_app = loop_app.clone();
                            loop_in_flight.fetch_add(1, Ordering::SeqCst);
                            workers.spawn(async move {
                                let _ = worker_app.process_update_arc(update).await;
                            });
                        } else {
                            queue_open = false;
                        }
                    }
                }
            }
            loop_closed.store(true, Ordering::SeqCst);
        });

        Self {
            app,
            tx,
            closed,
            in_flight,
            cancel_workers,
            coordinator,
        }
    }

    pub fn app(&self) -> &Arc<Application> {
        &self.app
    }

    /// Submit an update, awaiting queue capacity when full.
    pub async fn enqueue(&self, update: impl Into<Arc<Update>>) -> Result<(), EnqueueError> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(EnqueueError::Closed);
        }
        let item: Arc<Update> = update.into();
        self.tx.send(item).await.map_err(|_| EnqueueError::Closed)
    }

    /// Non-blocking submission used by `AckAfterEnqueue` webhook endpoints.
    pub fn try_enqueue(&self, update: impl Into<Arc<Update>>) -> Result<(), EnqueueError> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(EnqueueError::Closed);
        }
        let item: Arc<Update> = update.into();
        self.tx.try_send(item).map_err(|err| match err {
            mpsc::error::TrySendError::Full(_) => EnqueueError::Full,
            mpsc::error::TrySendError::Closed(_) => EnqueueError::Closed,
        })
    }

    /// Number of updates currently executing inside worker tasks.
    pub fn in_flight(&self) -> usize {
        self.in_flight.load(Ordering::SeqCst)
    }

    /// Reject new updates, drain the queue within `grace`, and cancel any
    /// remaining workers before returning `false` on timeout.
    pub async fn shutdown(self, grace: Duration) -> bool {
        self.closed.store(true, Ordering::SeqCst);
        let Self {
            tx,
            cancel_workers,
            mut coordinator,
            ..
        } = self;
        drop(tx);
        match tokio::time::timeout(grace, &mut coordinator).await {
            Ok(result) => result.is_ok(),
            Err(_) => {
                let _ = cancel_workers.send(());
                let _ = coordinator.await;
                false
            }
        }
    }
}
