use async_trait::async_trait;
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::_entities::tasks::Model as Task;

pub struct Worker {
    pub ctx: AppContext,
}

#[derive(Deserialize, Debug, Serialize)]
pub struct WorkerArgs {
    pub task_id: i64,
    pub user_id: i64,
}

#[async_trait]
impl BackgroundWorker<WorkerArgs> for Worker {
    /// Creates a new instance of the Worker with the given application context.
    ///
    /// This function is called when registering the worker with the queue system.
    ///
    /// # Parameters
    /// * `ctx` - The application context containing shared resources
    fn build(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }

    /// Performs the actual work when a job is processed.
    ///
    /// This is the main function that contains the worker's logic.
    /// It gets executed when a job is dequeued from the job queue.
    ///
    /// # Returns
    /// * `Result<()>` - Ok if the job completed successfully, Err otherwise
    async fn perform(&self, args: WorkerArgs) -> Result<()> {
        let done = Task::count_done_for_user(&self.ctx.db, args.user_id).await?;
        tracing::info!(
            task_id = args.task_id,
            user_id = args.user_id,
            done,
            "task_completed"
        );
        Ok(())
    }
}
