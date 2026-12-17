// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::process::ExitCode;

use a7n_ipc::{
    DEFAULT_UDP_PORT, IpcClient, IpcError, MachineId, NearbyMachine, PairingCode, Request,
    Response, Topic,
};
use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

mod clip;
mod config;
mod daemon;
mod events;
mod files;
mod layout;
mod logs;

#[derive(Debug, Parser)]
#[command(version, about = "Control the apeirogon daemon")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Print daemon events until interrupted.
    Events {
        /// Select event topics; defaults to all topics.
        #[arg(long, value_delimiter = ',')]
        topic: Vec<Topic>,
        /// Print one event JSON object per line.
        #[arg(long)]
        json: bool,
    },
    /// Create the initial config, refusing to overwrite an existing file.
    Init,
    /// Read or edit settings. Writes replace formatting and remove comments.
    #[command(
        after_help = "Setting values rewrites config.toml without preserving comments or formatting. hooks.<event> takes comma-separated arguments; an empty value removes the hook. Arguments containing commas must be written in config.toml."
    )]
    Config {
        #[command(subcommand)]
        command: config::Command,
    },
    /// Arrange the desk's machines on an interactive canvas.
    Layout,
    /// Show this machine, its paired peers and nearby unpaired machines.
    Status {
        /// Print the status as one JSON object.
        #[arg(long)]
        json: bool,
    },
    /// Pause outgoing input sharing and return focus home.
    Pause,
    /// Resume outgoing input sharing.
    Resume,
    /// Show clipboard availability, current copy metadata and paired-peer policies.
    #[command(
        after_help = "Change a peer's policy with: a7n config set peers.<id>.clipboard <both|send|receive|ask|off>"
    )]
    Clip {
        #[command(subcommand)]
        command: Option<clip::Command>,
    },
    /// Show a pairing code, or join a target using a code read from stdin.
    Pair {
        /// Peer IP, IP:port, or nearby machine id / unique hex prefix (at least 4 digits).
        target: Option<String>,
    },
    /// Remove a paired machine by id, unique hex prefix (at least 4), or exact name.
    Unpair { machine: String },
    /// Move focus to a machine by id, unique hex prefix (at least 4), or exact name.
    Switch { machine: String },
    /// Wake a paired machine without moving focus.
    Wake { machine: String },
    /// Manage the per-user daemon.
    Daemon {
        #[command(subcommand)]
        command: daemon::Command,
    },
    /// Read recent daemon events, even while the daemon is stopped.
    Logs {
        #[arg(short, long)]
        follow: bool,
        #[arg(short = 'n', default_value_t = 50)]
        lines: usize,
    },
    /// Offer files or folders to a paired peer and follow the transfer.
    Send {
        /// Peer name, machine id or unique hex prefix (at least 4 digits).
        peer: String,
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Return once the offer is made instead of following the transfer.
        #[arg(long)]
        no_wait: bool,
    },
    /// Answer or cancel file transfers.
    Files {
        #[command(subcommand)]
        command: files::Command,
    },
    /// Dial a paired peer by address when automatic discovery is unavailable.
    Connect {
        /// Peer IP or IP:port; IPv6 ports use [IP]:port.
        #[arg(value_parser = parse_addr)]
        addr: SocketAddr,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run(Cli::parse().command).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

async fn run(command: Command) -> Result<()> {
    let request = match command {
        Command::Events { topic, json } => return events::run(&topic, json).await,
        Command::Daemon { command } => return daemon::run(command).await,
        Command::Logs { follow, lines } => return logs::run(lines, follow).await,
        Command::Switch { machine } => Request::Switch {
            machine: resolve_machine(&machine).await?,
        },
        Command::Wake { machine } => Request::Wake {
            machine: resolve_machine(&machine).await?,
        },
        Command::Send {
            peer,
            paths,
            no_wait,
        } => return files::send(&peer, &paths, !no_wait).await,
        Command::Files { command } => return files::run(command).await,
        Command::Init => return config::init(),
        Command::Config { command } => return config::run(command).await,
        Command::Layout => return layout::run().await,
        Command::Status { json: true } => {
            let response = connect_client().await?.request(&Request::Status).await?;
            return match response {
                Response::Status(status) => status_json(&mut io::stdout().lock(), &status),
                response => write_response(&mut io::stdout().lock(), &response),
            };
        }
        Command::Status { json: false } => Request::Status,
        Command::Pause => Request::SetPaused { paused: true },
        Command::Resume => Request::SetPaused { paused: false },
        Command::Clip { command } => match command {
            None => Request::ClipboardStatus,
            Some(clip::Command::Accept) => {
                let Response::Clipboard(info) = connect_client()
                    .await?
                    .request(&Request::ClipboardStatus)
                    .await?
                else {
                    bail!("expected clipboard status from daemon");
                };
                let held = info
                    .held
                    .context("no clipboard copy is waiting for confirmation")?;
                {
                    let mut output = io::stdout().lock();
                    clip::write_held(&mut output, &held)?;
                    output.flush()?;
                }
                Request::ClipboardAccept {
                    machine: held.machine,
                    generation: held.generation,
                }
            }
            Some(clip::Command::Reject) => Request::ClipboardReject,
        },
        Command::Pair { target: None } => Request::PairHost,
        Command::Pair {
            target: Some(target),
        } => Request::PairJoin {
            addr: resolve_pair_addr(&target).await?,
            code: read_code()?,
        },
        Command::Unpair { machine } => Request::Unpair {
            machine: resolve_machine(&machine).await?,
        },
        Command::Connect { addr } => Request::Connect { addr },
    };
    let mut client = connect_client().await?;
    let response = client.request(&request).await?;
    write_response(&mut io::stdout().lock(), &response)
}

async fn connect_client() -> Result<IpcClient> {
    IpcClient::connect().await.map_err(|error| match error {
        IpcError::Socket(_) => anyhow::anyhow!("apeirogond is not running"),
        error => error.into(),
    })
}

async fn resolve_pair_addr(target: &str) -> Result<SocketAddr> {
    if let Ok(addr) = parse_addr(target) {
        return Ok(addr);
    }
    let mut client = connect_client().await?;
    match client.request(&Request::Status).await? {
        Response::Status(status) => {
            resolve_target(target, &status.nearby).map_err(anyhow::Error::msg)
        }
        Response::Error { message, .. } => bail!("{message}"),
        _ => bail!("expected status from daemon"),
    }
}

fn resolve_target(target: &str, nearby: &[NearbyMachine]) -> Result<SocketAddr, &'static str> {
    const MIN_PREFIX_LENGTH: usize = 4;
    if let Ok(addr) = parse_addr(target) {
        return Ok(addr);
    }
    if target.len() < MIN_PREFIX_LENGTH
        || target.len() > MachineId::LEN * 2
        || !target.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err("expected an IP address, IP:port, or machine id prefix of 4 to 32 hex digits");
    }
    let target = target.to_ascii_lowercase();
    let mut matches = nearby
        .iter()
        .filter(|machine| machine.id.to_string().starts_with(&target));
    let machine = matches
        .next()
        .ok_or("no nearby machine matches that id prefix")?;
    if matches.next().is_some() {
        return Err("ambiguous nearby machine id prefix; use more hex digits");
    }
    Ok(machine.addr)
}

async fn resolve_machine(target: &str) -> Result<MachineId> {
    let mut client = connect_client().await?;
    let Response::Status(status) = client.request(&Request::Status).await? else {
        bail!("expected status from daemon");
    };
    resolve_machine_id(
        target,
        std::iter::once((status.machine, status.name.as_str())).chain(
            status
                .peers
                .iter()
                .map(|peer| (peer.id, peer.name.as_str())),
        ),
    )
}

fn resolve_machine_id<'a>(
    target: &str,
    machines: impl Iterator<Item = (MachineId, &'a str)>,
) -> Result<MachineId> {
    let prefix = target.to_ascii_lowercase();
    let is_prefix = (4..=MachineId::LEN * 2).contains(&target.len())
        && target.bytes().all(|byte| byte.is_ascii_hexdigit());
    let mut matches = machines
        .filter(|(id, name)| *name == target || (is_prefix && id.to_string().starts_with(&prefix)));
    let (machine, _) = matches
        .next()
        .context("no machine matches that name or id prefix")?;
    if matches.next().is_some() {
        bail!("ambiguous machine name or id prefix; use the full id");
    }
    Ok(machine)
}

fn read_code() -> Result<PairingCode> {
    {
        let mut output = io::stdout().lock();
        write!(output, "Code: ").context("cannot write code prompt")?;
        output.flush().context("cannot write code prompt")?;
    }
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .context("cannot read pairing code")?;
    Ok(PairingCode::parse(input.trim())?)
}

fn parse_addr(input: &str) -> Result<SocketAddr, &'static str> {
    input
        .parse::<SocketAddr>()
        .or_else(|_| {
            input
                .parse::<IpAddr>()
                .map(|ip| SocketAddr::new(ip, DEFAULT_UDP_PORT))
        })
        .map_err(|_| "expected an IP address or IP:port (use [IPv6]:port for IPv6)")
}

fn status_json(output: &mut impl Write, status: &a7n_ipc::StatusInfo) -> Result<()> {
    serde_json::to_writer(&mut *output, status)?;
    writeln!(output)?;
    Ok(())
}

fn write_response(output: &mut impl Write, response: &Response) -> Result<()> {
    match response {
        Response::Clipboard(info) => clip::write_status(output, info)?,
        Response::Status(status) => {
            if status.paused {
                writeln!(output, "input sharing: paused")?;
            }
            if let Some(reason) = &status.input {
                writeln!(output, "input: unavailable ({reason})")?;
            }
            for permission in &status.missing_permissions {
                writeln!(output, "permission missing: {permission}")?;
            }
            for problem in &status.firewall {
                writeln!(output, "firewall: {problem}")?;
                if let Some(fix) = problem.fix() {
                    writeln!(output, "  fix: {fix}")?;
                }
            }
            writeln!(output, "{} {} (this machine)", status.name, status.machine)?;
            for peer in &status.peers {
                let state = if peer.waking {
                    "waking"
                } else if peer.connected {
                    "connected"
                } else {
                    "disconnected"
                };
                write!(output, "{} {} {state}", peer.name, peer.id)?;
                if !peer.connected
                    && let Some(problem) = &peer.problem
                {
                    write!(output, ": {}", link_problem(problem))?;
                }
                writeln!(output)?;
            }
            for held in &status.held_files {
                files::write_held(output, status, held)?;
            }
            for transfer in &status.transfers {
                files::write_transfer(output, status, transfer)?;
            }
            if !status.nearby.is_empty() {
                writeln!(output, "nearby")?;
                for machine in &status.nearby {
                    writeln!(output, "{} {}", machine.id, machine.addr)?;
                }
            }
        }
        Response::PairCode {
            code,
            expires_in_secs,
        } => {
            writeln!(output, "{code} (valid for {expires_in_secs} s)")?;
        }
        Response::Paired { machine, name } => {
            writeln!(output, "Paired with {name} ({machine})")?;
        }
        Response::Waking { name } => writeln!(output, "Waking {name}…")?,
        Response::Subscribed | Response::Event(_) => {
            bail!("unexpected subscription response from daemon")
        }
        Response::Done => {}
        Response::FilesOffered { .. } => bail!("unexpected file offer response from daemon"),
        Response::Recorded { .. } => bail!("unexpected recorded hotkey response from daemon"),
        Response::Layout(_) => bail!("unexpected layout response from daemon"),
        Response::Error { message, .. } => bail!("{message}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests;

fn link_problem(problem: &a7n_ipc::LinkProblem) -> String {
    use a7n_ipc::LinkProblem;

    match problem {
        LinkProblem::Unreachable => "unreachable; check the network and peer firewall".to_owned(),
        LinkProblem::Refused => "not accepting connections; is apeirogon running there?".to_owned(),
        LinkProblem::AuthFailed => "certificate does not match; pair again".to_owned(),
        LinkProblem::VersionMismatch { older: Some(name) } => {
            format!("different apeirogon versions; update {name}")
        }
        LinkProblem::VersionMismatch { older: None } => {
            "different apeirogon versions; update both machines".to_owned()
        }
        LinkProblem::Silent => {
            "stopped responding; check the peer and its network connection".to_owned()
        }
    }
}
