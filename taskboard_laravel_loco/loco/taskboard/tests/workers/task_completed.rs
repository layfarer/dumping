use loco_rs::{bgworker::BackgroundWorker, testing::prelude::*};
use serial_test::serial;
use taskboard::{
    app::App,
    workers::task_completed::{Worker, WorkerArgs},
};

#[tokio::test]
#[serial]
async fn test_run_task_completed_worker() {
    let boot = boot_test::<App>().await.unwrap();

    // Execute the worker ensuring that it operates in 'ForegroundBlocking' mode, which prevents the addition of your worker to the background
    assert!(
        Worker::perform_later(&boot.app_context, WorkerArgs {})
            .await
            .is_ok()
    );
    // Include additional assert validations after the execution of the worker
}
