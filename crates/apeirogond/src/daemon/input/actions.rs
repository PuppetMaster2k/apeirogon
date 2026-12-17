// SPDX-License-Identifier: GPL-3.0-or-later

use a7n_core::hotkey::{HotkeyMatcher, ShakeDetector};
use a7n_ipc::{Event, FocusReason};
use a7n_proto::v1::envelope::Body;

use super::{Action, Cursor, Daemon, EdgeResistance, Inject, landing_point};

impl Daemon {
    pub(in crate::daemon) async fn sync_grab(&mut self) {
        self.sync_local_inputs().await;
        self.input
            .grab(
                self.input.focus.is_driven()
                    || matches!(self.input.focus.cursor(), Cursor::Driving(_)),
            )
            .await;
    }

    pub(in crate::daemon) async fn sync_local_inputs(&mut self) {
        let inputs = if matches!(self.input.focus.cursor(), Cursor::Driving(_)) {
            self.input.local_inputs.clone()
        } else {
            Vec::new()
        };
        if let Some(capture) = &self.input.capture {
            if capture
                .control
                .send(a7n_platform::input::CaptureControl::LocalInputs(inputs))
                .await
                .is_err()
            {
                self.input.closed();
            }
        }
    }

    pub(in crate::daemon) async fn input_actions(&mut self, actions: Vec<Action>) {
        self.input_actions_because(actions, FocusReason::Ended)
            .await;
    }

    pub(in crate::daemon) async fn input_actions_because(
        &mut self,
        actions: Vec<Action>,
        reason: FocusReason,
    ) {
        for action in actions {
            match action {
                Action::EndedDriven => {
                    if let Some(by) = self.input.driver.take() {
                        self.publish(Event::Released { by });
                    }
                    let change = self.input.idle_cursor.ended_driven();
                    self.input.cursor_visibility(change).await;
                }
                Action::Send { peer, body } => {
                    if matches!(&body, Body::Focus(focus) if !focus.stay && focus.target == peer.as_bytes())
                    {
                        self.input.take_reason = Some(reason);
                    }
                    self.send_input(peer, body);
                }
                Action::Release(events) => {
                    self.input.reset_edge_state();
                    for event in events {
                        self.input.inject(Inject::Event(event)).await;
                    }
                }
                Action::Cursor(cursor) => {
                    let to = match cursor {
                        Cursor::Home => self.identity.machine_id,
                        Cursor::Driving(peer) => peer,
                    };
                    let from = std::mem::replace(&mut self.input.focused, to);
                    self.input.take_reason = None;
                    if from != to {
                        self.publish(Event::FocusChanged { from, to, reason });
                    }
                    let change = self
                        .input
                        .idle_cursor
                        .driving(matches!(cursor, Cursor::Driving(_)));
                    self.input.cursor_visibility(change).await;
                    self.input.shake = ShakeDetector::new(self.config.hotkeys.shake);
                    if cursor == Cursor::Home {
                        self.input.sink.landing_at_cursor();
                    }
                    self.input.reset_edge_state();
                    if let Cursor::Driving(peer) = cursor {
                        self.input.counter.reset();
                        self.snapshot_remap(peer);
                    }
                    self.input.resistance = EdgeResistance::new(0);
                    self.sync_grab().await;
                }
                Action::Driven {
                    owner,
                    landing,
                    resistance_px,
                } => {
                    if self.input.driver != Some(owner) {
                        self.input.driver = Some(owner);
                        self.publish(Event::Driven { by: owner });
                    }
                    let change = self.input.idle_cursor.driving(false);
                    self.input.cursor_visibility(change).await;
                    self.input.reset_edge_state();
                    self.input.hotkeys = HotkeyMatcher::new(self.config.bindings());
                    self.input.shake = ShakeDetector::new(self.config.hotkeys.shake);
                    self.input.tracker.reset();
                    self.configure_input_scales(owner);
                    self.input.resistance = EdgeResistance::new(resistance_px);
                    self.sync_grab().await;
                    if let (Some(landing), Some(injector)) = (&landing, &self.input.injector) {
                        let (x, y) = landing_point(injector.bounds, &injector.monitors, landing);
                        self.input.inject(Inject::Warp { x, y }).await;
                        self.input.sink.landing(x, y);
                    } else if landing.is_none() {
                        self.input.sink.landing_at_cursor();
                    }
                }
            }
        }
    }
}
