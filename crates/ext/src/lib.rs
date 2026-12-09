//! # tgbot-ext
//!
//! Application layer on top of [`tgbot_rs`], porting the Go
//! [`cloudapp3/tgbot/ext`](https://github.com/cloudapp3/tgbot/tree/master/ext)
//! package to idiomatic Rust:
//!
//! * priority-ordered handler groups (`lower` runs earlier, e.g. `-20` before `0`)
//!   with global and group-level middleware;
//! * composable [`Filter`] predicates (`command`, `callback_prefix`, `messages`,
//!   `group_chat`, `.and(...)`, `.or(...)`, `.not()`) and [`Outcome`] propagation control;
//! * bounded [`Dispatcher`] worker pool (`mpsc` queue + `Semaphore` concurrency
//!   cap + per-update timeout + worker panic isolation);
//! * [`run_polling`] long-polling driver with `429 retry_after` & exponential backoff;
//! * framework-agnostic [`WebhookIngestor`] with constant-time secret verification,
//!   payload size guard, and `AckAfterEnqueue` (`503` on full queue) or `Sync` modes;
//! * [`RetryTransport`] for selective idempotent retries and [`MockTransport`] for
//!   zero-port offline integration tests.

pub mod codec;
pub mod context;
pub mod dispatcher;
pub mod filter;
pub mod polling;
pub mod retry;
pub mod router;
pub mod webhook;

pub use codec::{
    call_stack_safe, decode_large_value_async, decode_update_slice, decode_update_value,
};
pub use context::{Context, Outcome, ParsedCommand, UpdateKind, parse_command_str};
pub use dispatcher::{Dispatcher, EnqueueError};
pub use filter::{Filter, FilterBox, filters};
pub use polling::{PollingOptions, run_polling};
pub use retry::{MockTransport, RecordedCall, RetryPolicy, RetryTransport};
pub use router::{
    Application, ApplicationBuilder, ErrorHook, Group, HandlerFn, HandlerFuture, MiddlewareFn,
    Next, handler_fn, middleware_fn,
};
pub use webhook::{
    DEFAULT_MAX_WEBHOOK_BODY_BYTES, WEBHOOK_SECRET_HEADER, WebhookError, WebhookIngestor,
    WebhookMode, constant_time_eq,
};

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use tokio::sync::Mutex;

    use super::*;
    use tgbot_rs::Bot;
    use tgbot_rs::methods::GetMeParams;
    use tgbot_rs::types::Update;

    fn sample_message_json(update_id: i64, chat_id: i64, text: &str) -> serde_json::Value {
        serde_json::json!({
            "update_id": update_id,
            "message": {
                "message_id": update_id * 10,
                "date": 1765000000,
                "chat": { "id": chat_id, "type": "supergroup", "title": "Rustaceans" },
                "from": { "id": 42, "is_bot": false, "first_name": "Alice" },
                "text": text
            }
        })
    }

    fn sample_message_update(update_id: i64, chat_id: i64, text: &str) -> Arc<Update> {
        decode_update_value(&sample_message_json(update_id, chat_id, text))
            .expect("valid sample message update")
    }

    #[tokio::test]
    async fn priority_groups_middleware_and_propagation_order() {
        let mock = MockTransport::new();
        let bot = Bot::with_transport("123:TEST", Arc::new(mock));
        let trace: Arc<Mutex<Vec<&'static str>>> = Arc::new(Mutex::new(Vec::new()));

        let t_global = trace.clone();
        let global_mw = middleware_fn(move |ctx, next| {
            let t = t_global.clone();
            async move {
                t.lock().await.push("global_before");
                let res = next.run(ctx).await;
                t.lock().await.push("global_after");
                res
            }
        });

        let t_cmd = trace.clone();
        let t_audit = trace.clone();
        let t_mod = trace.clone();

        let app = Application::builder(bot)
            .middleware(global_mw)
            // Registered out of order to prove priority sorting (-20 -> -5 -> 0).
            .group(0, filters::messages(), move |g| {
                let t = t_mod.clone();
                g.add_handler(filters::group_chat(), move |_ctx| {
                    let t = t.clone();
                    async move {
                        t.lock().await.push("moderation");
                        Ok(Outcome::Stop)
                    }
                });
            })
            .group(-20, filters::any_command(), move |g| {
                let t = t_cmd.clone();
                g.add_handler(filters::command("status"), move |ctx| {
                    let t = t.clone();
                    async move {
                        let cmd = ctx.command().unwrap();
                        assert_eq!(cmd.name, "status");
                        assert_eq!(cmd.args, "verbose");
                        t.lock().await.push("cmd_status");
                        Ok(Outcome::Stop)
                    }
                });
            })
            .group(-5, filters::messages(), move |g| {
                let t = t_audit.clone();
                g.add_handler(filters::all(), move |_ctx| {
                    let t = t.clone();
                    async move {
                        t.lock().await.push("observer_continue");
                        Ok(Outcome::Continue)
                    }
                });
            })
            .build();

        // 1) "/status@my_bot verbose" hits priority -20 and stops propagation before -5 and 0.
        let out1 = app
            .process_update(sample_message_update(1, -1001, "/status@my_bot verbose"))
            .await
            .unwrap();
        assert_eq!(out1, Outcome::Stop);
        assert_eq!(
            *trace.lock().await,
            vec!["global_before", "cmd_status", "global_after"]
        );

        // 2) Normal chat message skips -20, hits -5 (Outcome::Continue), then hits 0 (Outcome::Stop).
        trace.lock().await.clear();
        let out2 = app
            .process_update(sample_message_update(2, -1001, "hello world"))
            .await
            .unwrap();
        assert_eq!(out2, Outcome::Stop);
        assert_eq!(
            *trace.lock().await,
            vec![
                "global_before",
                "observer_continue",
                "global_after",
                "global_before",
                "moderation",
                "global_after"
            ]
        );
    }

    #[tokio::test]
    async fn webhook_ingestor_enforces_secret_size_and_bounded_backpressure() {
        let mock = MockTransport::new();
        let bot = Bot::with_transport("123:TEST", Arc::new(mock));
        let gate = Arc::new(tokio::sync::Notify::new());
        let gate_worker = gate.clone();
        let processed = Arc::new(AtomicUsize::new(0));
        let processed_worker = processed.clone();

        let app = Arc::new(
            Application::builder(bot)
                .max_concurrent_updates(1)
                .queue_size(1)
                .handler(0, filters::all(), move |_ctx| {
                    let g = gate_worker.clone();
                    let p = processed_worker.clone();
                    async move {
                        g.notified().await;
                        p.fetch_add(1, Ordering::SeqCst);
                        Ok(Outcome::Stop)
                    }
                })
                .build(),
        );

        let ingestor = WebhookIngestor::new(app, "s3cr3t-token", WebhookMode::AckAfterEnqueue)
            .with_max_body_bytes(2048);

        let body1 = serde_json::to_vec(&sample_message_json(1, -1001, "one")).unwrap();
        let body2 = serde_json::to_vec(&sample_message_json(2, -1001, "two")).unwrap();
        let body3 = serde_json::to_vec(&sample_message_json(3, -1001, "three")).unwrap();

        // Missing or wrong secret -> 401
        assert_eq!(
            ingestor
                .ingest(None, &body1)
                .await
                .unwrap_err()
                .status_code(),
            401
        );
        assert_eq!(
            ingestor
                .ingest(Some("wrong"), &body1)
                .await
                .unwrap_err()
                .status_code(),
            401
        );

        // Oversized payload -> 413
        let huge = vec![b' '; 4096];
        assert_eq!(
            ingestor
                .ingest(Some("s3cr3t-token"), &huge)
                .await
                .unwrap_err()
                .status_code(),
            413
        );

        // First update enters worker (permit consumed); second buffers in queue (capacity 1); third overflows -> 503!
        ingestor.ingest(Some("s3cr3t-token"), &body1).await.unwrap();
        tokio::time::sleep(Duration::from_millis(25)).await;
        ingestor.ingest(Some("s3cr3t-token"), &body2).await.unwrap();
        let overflow = ingestor.ingest(Some("s3cr3t-token"), &body3).await;
        assert_eq!(overflow.unwrap_err().status_code(), 503);

        // Release both workers and verify clean drain.
        gate.notify_one();
        tokio::time::sleep(Duration::from_millis(20)).await;
        gate.notify_one();
        assert!(ingestor.shutdown(Duration::from_secs(2)).await);
        assert_eq!(processed.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn retry_transport_retries_429_and_transient_errors_only_on_allowed_methods() {
        let mock = MockTransport::new();
        mock.enqueue_rate_limit("getMe", 0);
        mock.enqueue_transport_error("getMe", "temporary reset");
        mock.enqueue_ok(
            "getMe",
            serde_json::json!({
                "id": 99,
                "is_bot": true,
                "first_name": "vmbot"
            }),
        );

        // Non-idempotent sendMessage must NOT retry automatically on transport failure.
        mock.enqueue_transport_error("sendMessage", "connection dropped");

        let retry = RetryTransport::new(
            mock.clone(),
            RetryPolicy {
                max_attempts: 3,
                initial_delay: Duration::from_millis(5),
                max_delay: Duration::from_millis(20),
                ..RetryPolicy::idempotent_moderation()
            },
        );
        let bot = Bot::with_transport("123:TEST", Arc::new(retry));

        let me = bot.get_me(&GetMeParams::new()).await.unwrap();
        assert_eq!(me.id, 99);
        assert_eq!(mock.calls_for("getMe").len(), 3);

        let send_err = bot
            .send_message(&tgbot_rs::methods::SendMessageParams::new(42i64, "hi"))
            .await
            .unwrap_err();
        assert!(matches!(send_err, tgbot_rs::Error::Transport(_)));
        assert_eq!(mock.calls_for("sendMessage").len(), 1);
    }

    #[tokio::test]
    async fn polling_driver_advances_offset_and_stops_cleanly() {
        let mock = MockTransport::new();
        mock.enqueue_ok(
            "getUpdates",
            serde_json::json!([
                sample_message_json(10, -1009, "first"),
                sample_message_json(11, -1009, "second")
            ]),
        );

        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
        let stop_cell = Arc::new(Mutex::new(Some(stop_tx)));
        let seen = Arc::new(AtomicUsize::new(0));

        let stop_for_handler = stop_cell.clone();
        let seen_for_handler = seen.clone();

        let bot = Bot::with_transport("123:TEST", Arc::new(mock.clone()));
        let app = Arc::new(
            Application::builder(bot)
                .handler(0, filters::messages(), move |_ctx| {
                    let s = seen_for_handler.clone();
                    let tx = stop_for_handler.clone();
                    async move {
                        if s.fetch_add(1, Ordering::SeqCst) + 1 == 2
                            && let Some(sender) = tx.lock().await.take()
                        {
                            let _ = sender.send(());
                        }
                        Ok(Outcome::Stop)
                    }
                })
                .build(),
        );

        mock.on_method("getUpdates", |body| {
            assert_eq!(body.get("offset").and_then(|v| v.as_i64()), Some(12));
            Ok(serde_json::json!([]))
        });

        run_polling(
            app,
            PollingOptions::default()
                .with_allowed_kinds(&[UpdateKind::Message])
                .with_poll_timeout_secs(1),
            async move {
                let _ = stop_rx.await;
            },
        )
        .await
        .unwrap();

        assert_eq!(seen.load(Ordering::SeqCst), 2);
        let calls = mock.calls_for("getUpdates");
        assert!(!calls.is_empty());
        assert_eq!(calls[0]["allowed_updates"], serde_json::json!(["message"]));
    }

    #[tokio::test]
    async fn dispatcher_isolates_worker_panic_without_killing_subsequent_updates() {
        let mock = MockTransport::new();
        let bot = Bot::with_transport("123:TEST", Arc::new(mock));
        let errors = Arc::new(AtomicUsize::new(0));
        let ok_count = Arc::new(AtomicUsize::new(0));

        let errors_hook = errors.clone();
        let ok_worker = ok_count.clone();
        let app = Arc::new(
            Application::builder(bot)
                .on_error(move |_ctx, _msg| {
                    errors_hook.fetch_add(1, Ordering::SeqCst);
                })
                .handler(0, filters::messages(), move |ctx| {
                    let ok_worker = ok_worker.clone();
                    async move {
                        let text = ctx
                            .effective_message()
                            .and_then(|m| m.text.as_deref())
                            .unwrap_or("");
                        if text == "boom" {
                            panic!("simulated handler panic");
                        }
                        ok_worker.fetch_add(1, Ordering::SeqCst);
                        Ok(Outcome::Stop)
                    }
                })
                .build(),
        );

        let dispatcher = Dispatcher::new(app);
        dispatcher
            .enqueue(sample_message_update(1, -1001, "boom"))
            .await
            .unwrap();
        dispatcher
            .enqueue(sample_message_update(2, -1001, "healthy"))
            .await
            .unwrap();
        assert!(dispatcher.shutdown(Duration::from_secs(2)).await);
        assert_eq!(errors.load(Ordering::SeqCst), 1);
        assert_eq!(ok_count.load(Ordering::SeqCst), 1);
    }
    #[tokio::test]
    async fn dispatcher_cancels_workers_before_returning_from_grace_timeout() {
        struct WorkerGuard(Arc<AtomicUsize>);
        impl Drop for WorkerGuard {
            fn drop(&mut self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let started = Arc::new(tokio::sync::Notify::new());
        let dropped = Arc::new(AtomicUsize::new(0));
        let app = Arc::new(
            Application::builder(Bot::with_transport(
                "123:TEST",
                Arc::new(MockTransport::new()),
            ))
            .handler(0, filters::all(), {
                let started = started.clone();
                let dropped = dropped.clone();
                move |_| {
                    let started = started.clone();
                    let dropped = dropped.clone();
                    async move {
                        let _guard = WorkerGuard(dropped);
                        started.notify_one();
                        std::future::pending().await
                    }
                }
            })
            .build(),
        );
        let dispatcher = Dispatcher::new(app);
        dispatcher
            .enqueue(sample_message_update(1, -1001, "waiting"))
            .await
            .unwrap();
        started.notified().await;
        assert!(!dispatcher.shutdown(Duration::from_millis(10)).await);
        assert_eq!(dropped.load(Ordering::SeqCst), 1);
    }
}
