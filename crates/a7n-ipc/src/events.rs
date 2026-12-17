// SPDX-License-Identifier: GPL-3.0-or-later

use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::types::machine_id;
use crate::{ClipboardKind, LinkProblem, MachineId, SendOutcome, TransferDirection};

/// Local event categories; an empty subscription selects all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Topic {
    Focus,
    Peers,
    Desk,
    Transfer,
}

#[derive(Debug, thiserror::Error)]
#[error("unknown topic; expected focus, peers, desk, or transfer")]
pub struct InvalidTopic;

impl FromStr for Topic {
    type Err = InvalidTopic;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "focus" => Ok(Self::Focus),
            "peers" => Ok(Self::Peers),
            "desk" => Ok(Self::Desk),
            "transfer" => Ok(Self::Transfer),
            _ => Err(InvalidTopic),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusReason {
    Edge,
    Hotkey,
    Switch,
    Takeover,
    Ended,
}

/// Metadata only: never input codes, contents, file names or paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Event {
    FocusChanged {
        #[serde(with = "machine_id")]
        from: MachineId,
        #[serde(with = "machine_id")]
        to: MachineId,
        reason: FocusReason,
    },
    Driven {
        #[serde(with = "machine_id")]
        by: MachineId,
    },
    Released {
        #[serde(with = "machine_id")]
        by: MachineId,
    },
    PeerConnected {
        #[serde(with = "machine_id")]
        machine: MachineId,
    },
    PeerDisconnected {
        #[serde(with = "machine_id")]
        machine: MachineId,
        problem: Option<LinkProblem>,
    },
    Waking {
        #[serde(with = "machine_id")]
        machine: MachineId,
    },
    Paused,
    Resumed,
    LayoutChanged {
        version: u64,
    },
    ClipboardReceived {
        #[serde(with = "machine_id")]
        machine: MachineId,
        kinds: Vec<ClipboardKind>,
        size: u64,
    },
    TransferFinished {
        #[serde(with = "machine_id")]
        peer: MachineId,
        direction: TransferDirection,
        outcome: SendOutcome,
        files: u64,
        bytes: u64,
    },
    Lagged {
        missed: u64,
    },
}

impl Event {
    /// Event kind tags, including the non-hookable delivery notice `lagged`.
    pub const KINDS: &[&str] = &[
        "focus_changed",
        "driven",
        "released",
        "peer_connected",
        "peer_disconnected",
        "waking",
        "paused",
        "resumed",
        "layout_changed",
        "clipboard_received",
        "transfer_finished",
        "lagged",
    ];

    /// The stable JSON kind tag for this event.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::FocusChanged { .. } => "focus_changed",
            Self::Driven { .. } => "driven",
            Self::Released { .. } => "released",
            Self::PeerConnected { .. } => "peer_connected",
            Self::PeerDisconnected { .. } => "peer_disconnected",
            Self::Waking { .. } => "waking",
            Self::Paused => "paused",
            Self::Resumed => "resumed",
            Self::LayoutChanged { .. } => "layout_changed",
            Self::ClipboardReceived { .. } => "clipboard_received",
            Self::TransferFinished { .. } => "transfer_finished",
            Self::Lagged { .. } => "lagged",
        }
    }

    /// Delivery notices have no topic and bypass the subscription filter.
    #[must_use]
    pub fn topic(&self) -> Option<Topic> {
        match self {
            Self::FocusChanged { .. } | Self::Driven { .. } | Self::Released { .. } => {
                Some(Topic::Focus)
            }
            Self::PeerConnected { .. } | Self::PeerDisconnected { .. } | Self::Waking { .. } => {
                Some(Topic::Peers)
            }
            Self::Paused | Self::Resumed | Self::LayoutChanged { .. } => Some(Topic::Desk),
            Self::ClipboardReceived { .. } | Self::TransferFinished { .. } => Some(Topic::Transfer),
            Self::Lagged { .. } => None,
        }
    }
}
