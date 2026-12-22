//! Исполнение конвейера: Command с каналами между стадиями (урок 23.5).

use crate::pipeline::Pipeline;
use std::process::{Command, Stdio};

#[derive(Debug, PartialEq)]
pub enum ExecutionError {
    Spawn,
    Wait,
}

/// Исполнение конвейера: каждая стадия — процесс, выходы соединены каналами.
pub fn execute_pipeline(pipeline: &Pipeline) -> Result<Vec<i32>, ExecutionError> {
    let mut children = Vec::new();
    let mut previous_stdout: Option<std::process::ChildStdout> = None;

    for (index, stage) in pipeline.stages.iter().enumerate() {
        let mut command = Command::new(&stage.program);
        command.args(&stage.args);

        if let Some(stdout) = previous_stdout.take() {
            command.stdin(Stdio::from(stdout));
        } else {
            command.stdin(Stdio::null());
        }

        let last = index + 1 == pipeline.stages.len();
        command.stdout(if last {
            Stdio::inherit()
        } else {
            Stdio::piped()
        });

        let mut child = command.spawn().map_err(|_| ExecutionError::Spawn)?;
        previous_stdout = child.stdout.take();
        children.push(child);
    }

    let mut codes = Vec::new();
    for mut child in children {
        let status = child.wait().map_err(|_| ExecutionError::Wait)?;
        codes.push(status.code().unwrap_or(-1));
    }
    Ok(codes)
}

#[cfg(test)]
#[path = "../tests/runner_tests.rs"]
mod tests;
