//! Asynchronous click tracking.
//!
//! The redirect handler must stay fast, so it never touches the database for
//! analytics: it drops a [`ClickEvent`] into a bounded `tokio::mpsc` channel
//! (`try_send`, never blocks). A background [`ClickWorker`] drains the channel
//! and writes events in batches, one transaction per batch.
use std::{sync::Arc, time::Duration};

use shortener_core::{model::ClickEvent, repository::ClickRepository};
use tokio::{sync::mpsc, time};

#[derive(Clone)]
pub struct ClickRecorder {
    tx: mpsc::Sender<ClickEvent>,
}

impl ClickRecorder {
    /// Queue a click. If the queue is full, the click is dropped (and logged).
    /// Losing analytics is better than slowing down redirects.
    pub fn record(&self, event: ClickEvent) {
        if let Err(e) = self.tx.try_send(event) {
            tracing::warn!("click event dropped: {e}");
        }
    }
}

pub struct ClickWorker {
    rx: mpsc::Receiver<ClickEvent>,
    repo: Arc<dyn ClickRepository>,
    batch_size: usize,
    flush_every: Duration,
}

impl ClickWorker {
    /// Run until every [`ClickRecorder`] has been dropped, then flush what
    /// is left. Spawn it with `tokio::spawn` and `await` the handle on shutdown.
    pub async fn run(mut self) {
        let mut buffer = Vec::with_capacity(self.batch_size);
        let mut ticker = time::interval(self.flush_every);
        ticker.set_missed_tick_behavior(time::MissedTickBehavior::Delay);

        loop {
            tokio::select! {
                received = self.rx.recv_many(&mut buffer, self.batch_size) => {
                    if received == 0 {
                        // Channel closed and drained
                        self.flush(&mut buffer).await;
                        tracing::info!("click worker stopped");
                        return;
                    }
                    if buffer.len() >= self.batch_size {
                        self.flush(&mut buffer).await;
                    }
                }
                _ = ticker.tick() => self.flush(&mut buffer).await,
            }
        }
    }

    async fn flush(&self, buffer: &mut Vec<ClickEvent>) {
        if buffer.is_empty() {
            return;
        }
        let batch = std::mem::take(buffer);
        if let Err(err) = self.repo.record_batch(&batch).await {
            tracing::error!(count = batch.len(), "failed to persist click batch: {err}");
        } else {
            tracing::debug!(count = batch.len(), "persisted click batch");
        }
    }
}

pub fn channel(
    repo: Arc<dyn ClickRepository>,
    queue: usize,
    batch_size: usize,
    flush_every: Duration,
) -> (ClickRecorder, ClickWorker) {
    let (tx, rx) = mpsc::channel(queue.max(1));
    (
        ClickRecorder { tx },
        ClickWorker {
            rx,
            repo,
            batch_size: batch_size.max(1),
            flush_every,
        },
    )
}
