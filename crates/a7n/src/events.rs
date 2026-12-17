// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::io::{self, Write};

use a7n_ipc::{Event, FocusReason, MachineId, Request, Response, SendOutcome, Topic, format_size};
use anyhow::{Result, bail};

use super::{connect_client, files::direction_label, link_problem};

pub(crate) async fn run(topics: &[Topic], json: bool) -> Result<()> {
    let names = if json {
        HashMap::new()
    } else {
        machine_names().await?
    };
    let mut subscription = connect_client().await?.subscribe(topics).await?;
    let mut output = io::stdout().lock();
    loop {
        let event = subscription.next().await?;
        if json {
            serde_json::to_writer(&mut output, &event)?;
            writeln!(output)?;
        } else {
            write_event(&mut output, &event, &names)?;
        }
        output.flush()?;
    }
}

async fn machine_names() -> Result<HashMap<MachineId, String>> {
    match connect_client().await?.request(&Request::Status).await? {
        Response::Status(status) => Ok(std::iter::once((status.machine, status.name))
            .chain(status.peers.into_iter().map(|peer| (peer.id, peer.name)))
            .collect()),
        Response::Error { message, .. } => bail!("{message}"),
        _ => bail!("expected status from daemon"),
    }
}

fn write_event(
    output: &mut impl Write,
    event: &Event,
    names: &HashMap<MachineId, String>,
) -> io::Result<()> {
    let name = |id: &MachineId| names.get(id).cloned().unwrap_or_else(|| id.to_string());
    match event {
        Event::FocusChanged { from, to, reason } => writeln!(
            output,
            "focus: {} -> {} ({})",
            name(from),
            name(to),
            focus_reason(*reason)
        ),
        Event::Driven { by } => writeln!(output, "driven by {}", name(by)),
        Event::Released { by } => writeln!(output, "released by {}", name(by)),
        Event::PeerConnected { machine } => writeln!(output, "connected: {}", name(machine)),
        Event::PeerDisconnected { machine, problem } => {
            write!(output, "disconnected: {}", name(machine))?;
            if let Some(problem) = problem {
                write!(output, " ({})", link_problem(problem))?;
            }
            writeln!(output)
        }
        Event::Waking { machine } => writeln!(output, "waking: {}", name(machine)),
        Event::Paused => writeln!(output, "paused"),
        Event::Resumed => writeln!(output, "resumed"),
        Event::LayoutChanged { version } => writeln!(output, "layout changed (version {version})"),
        Event::ClipboardReceived {
            machine,
            kinds,
            size,
        } => {
            write!(output, "clipboard from {}: ", name(machine))?;
            if kinds.is_empty() {
                write!(output, "files, ")?;
            }
            for kind in kinds {
                write!(output, "{kind}, ")?;
            }
            writeln!(output, "{}", format_size(*size))
        }
        Event::TransferFinished {
            peer,
            direction,
            outcome,
            files,
            bytes,
        } => writeln!(
            output,
            "transfer {} {} {}: {}, {files} files, {}",
            direction_label(*direction),
            match direction {
                a7n_ipc::TransferDirection::Send => "to",
                a7n_ipc::TransferDirection::Receive => "from",
            },
            name(peer),
            match outcome {
                SendOutcome::Completed => "completed",
                SendOutcome::Failed => "failed",
                SendOutcome::Cancelled => "cancelled",
            },
            format_size(*bytes)
        ),
        Event::Lagged { missed } => writeln!(output, "lagged: {missed} events missed"),
    }
}

fn focus_reason(reason: FocusReason) -> &'static str {
    match reason {
        FocusReason::Edge => "edge",
        FocusReason::Hotkey => "hotkey",
        FocusReason::Switch => "switch",
        FocusReason::Takeover => "takeover",
        FocusReason::Ended => "ended",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_event_unknown_machine_falls_back_to_id() {
        // Arrange
        let known = MachineId::try_from(&[1; MachineId::LEN][..]).expect("valid machine id length");
        let unknown =
            MachineId::try_from(&[2; MachineId::LEN][..]).expect("valid machine id length");
        let names = HashMap::from([(known, "laptop".to_owned())]);
        let event = Event::FocusChanged {
            from: known,
            to: unknown,
            reason: FocusReason::Edge,
        };
        let mut output = Vec::new();

        // Act
        write_event(&mut output, &event, &names).expect("writing to a Vec cannot fail");

        // Assert
        assert_eq!(
            output,
            format!("focus: laptop -> {unknown} (edge)\n").as_bytes()
        );
    }
}
