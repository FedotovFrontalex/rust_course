//! Тесты к задачам урока 12.8: асинхронные методы типажей, фьючерсы в `Box` и замыкания.

use std::cell::Cell;
use std::time::Duration;

use super::*;

#[tokio::test]
async fn fetch_all_returns_every_record() {
    let records = fetch_all(&MemoryFetch, &["ada", "ada"]).await;

    assert_eq!(
        records,
        Ok(vec!["запись ada".to_string(), "запись ada".to_string()])
    );
}

#[tokio::test]
async fn fetch_all_reports_the_first_missing_name() {
    let error = fetch_all(&MemoryFetch, &["ada", "ghost"]).await.expect_err("ghost нет");

    assert!(error.contains("ghost"), "получилось {error:?}");
}

#[tokio::test]
async fn fetch_all_handles_no_names() {
    assert_eq!(fetch_all(&MemoryFetch, &[]).await, Ok(Vec::<String>::new()));
}

#[tokio::test]
async fn later_wait_returns_its_number() {
    assert_eq!(Later(7).wait().await, 7);
}

#[tokio::test]
async fn later_wait_future_is_send() {
    let task = tokio::spawn(async move { Later(21).wait().await });

    assert_eq!(task.await.expect("задача не паниковала"), 21);
}

#[tokio::test]
async fn ping_run_returns_its_result() {
    assert_eq!(Ping(2).run().await, 2);
}

#[tokio::test]
async fn different_jobs_share_one_list() {
    let jobs: Vec<Box<dyn Job>> = vec![Box::new(Now(1)), Box::new(Ping(2))];
    let mut results = Vec::new();

    for job in &jobs {
        results.push(job.run().await);
    }

    assert_eq!(results, vec![1, 2]);
}

#[tokio::test]
async fn sum_to_adds_every_number() {
    assert_eq!(sum_to(10).await, 55);
    assert_eq!(sum_to(0).await, 0);
    assert_eq!(sum_to(1_000).await, 500_500);
}

#[tokio::test]
async fn retry_stops_at_the_first_success() {
    let calls = Cell::new(0);
    let operation = async || {
        calls.set(calls.get() + 1);
        tokio::time::sleep(Duration::from_millis(1)).await;

        if calls.get() >= 3 {
            Some(calls.get())
        } else {
            None
        }
    };

    assert_eq!(retry(5, operation).await, Some(3));
    assert_eq!(calls.get(), 3);
}

#[tokio::test]
async fn retry_gives_up_after_the_last_attempt() {
    let calls = Cell::new(0);
    let operation = async || {
        calls.set(calls.get() + 1);

        None::<u32>
    };

    assert_eq!(retry(4, operation).await, None);
    assert_eq!(calls.get(), 4);
}

#[tokio::test]
async fn retry_makes_no_attempt_without_attempts() {
    assert_eq!(retry(0, async || Some(1)).await, None);
}
