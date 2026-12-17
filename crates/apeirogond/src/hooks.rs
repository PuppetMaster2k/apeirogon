// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::io;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use a7n_ipc::Event;
use a7n_proto::MachineId;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::{Instant, timeout};

// Bound queued work when a local script cannot keep up with daemon events.
pub(crate) const HOOK_QUEUE_CAPACITY: usize = 32;
// A stuck script must not indefinitely block later events.
const HOOK_TIMEOUT: Duration = Duration::from_secs(10);
const MACHINE_FIELDS: &[&str] = &["from", "to", "by", "machine", "peer"];

pub(crate) struct HookRun {
    event: &'static str,
    program: String,
    args: Vec<String>,
    env: BTreeMap<String, String>,
}

fn hook_run<'a>(
    event: &Event,
    command: &[String],
    names: impl Fn(MachineId) -> Option<&'a str>,
) -> Option<HookRun> {
    let (program, args) = command.split_first()?;
    let Value::Object(fields) = serde_json::to_value(event).ok()? else {
        return None;
    };
    let mut env = BTreeMap::from([("A7N_EVENT".into(), event.kind().into())]);
    for (field, value) in fields {
        if field == "kind" || value.is_null() {
            continue;
        }
        let key = format!("A7N_{}", field.to_uppercase());
        let value = match value {
            Value::String(text) => text,
            value => value.to_string(),
        };
        if MACHINE_FIELDS.contains(&field.as_str())
            && let Some(name) = value.parse().ok().and_then(&names)
        {
            env.insert(format!("{key}_NAME"), name.into());
        }
        env.insert(key, value);
    }
    Some(HookRun {
        event: event.kind(),
        program: program.clone(),
        args: args.to_vec(),
        env,
    })
}

pub(crate) fn publish<'a>(
    sender: &mpsc::Sender<HookRun>,
    event: &Event,
    commands: &BTreeMap<String, Vec<String>>,
    names: impl Fn(MachineId) -> Option<&'a str>,
) {
    if let Some(command) = commands.get(event.kind())
        && let Some(run) = hook_run(event, command, names)
    {
        enqueue(sender, run);
    }
}

fn enqueue(sender: &mpsc::Sender<HookRun>, run: HookRun) {
    let event = run.event;
    if sender.try_send(run).is_err() {
        crate::log::event!("kind=hook_dropped event={event}");
    }
}

pub(crate) async fn run(mut receiver: mpsc::Receiver<HookRun>) {
    while let Some(run) = receiver.recv().await {
        run_hook(run).await;
    }
}

async fn run_hook(run: HookRun) {
    let mut command = a7n_platform::process::hidden_command(&run.program);
    command.args(&run.args).envs(&run.env);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Aborting the runner during daemon shutdown must also terminate its child.
    command.kill_on_drop(true);
    let event = run.event;
    let start = Instant::now();
    let Ok(mut child) = command.spawn() else {
        crate::log::event!("kind=hook_spawn_failed event={event}");
        return;
    };
    let result = wait_or_kill(&mut child).await;
    let ms = start.elapsed().as_millis();
    match result {
        Ok(Some(status)) => {
            let status = status
                .code()
                .map_or_else(|| "signal".into(), |code| code.to_string());
            crate::log::event!("kind=hook_run event={event} status={status} ms={ms}");
        }
        Ok(None) => crate::log::event!("kind=hook_timeout event={event} ms={ms}"),
        Err(_) => crate::log::event!("kind=hook_run event={event} status=error ms={ms}"),
    }
}

trait HookProcess {
    async fn wait(&mut self) -> io::Result<ExitStatus>;
    async fn kill(&mut self) -> io::Result<()>;
}

impl HookProcess for tokio::process::Child {
    async fn wait(&mut self) -> io::Result<ExitStatus> {
        Self::wait(self).await
    }

    async fn kill(&mut self) -> io::Result<()> {
        // Tokio's kill waits for the child, avoiding zombies after a timeout.
        Self::kill(self).await
    }
}

async fn wait_or_kill(process: &mut impl HookProcess) -> io::Result<Option<ExitStatus>> {
    if let Ok(result) = timeout(HOOK_TIMEOUT, process.wait()).await {
        return result.map(Some);
    }
    process.kill().await?;
    Ok(None)
}

#[cfg(test)]
mod tests;
