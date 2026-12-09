use laravel::queue::{Queueable, job};

use crate::models::{Task, TaskStatus};

#[derive(Queueable)]
pub struct NotifyTaskCompleted {
    pub task: Task,
}

#[job]
impl NotifyTaskCompleted {
    async fn handle(self) -> laravel::Result<()> {
        let done = Task::query()
            .filter(Task::user_id.eq(self.task.user_id) & Task::status.eq(TaskStatus::Done))
            .count()
            .await?;

        tracing::info!(
            task_id = self.task.id,
            user_id = self.task.user_id,
            done,
            "task completed"
        );
        Ok(())
    }
}
