// SPDX-License-Identifier: GPL-3.0-or-later

use a7n_platform::input::Inject;
use a7n_proto::v1::{Envelope, InputBatch, envelope::Body, input_event::Event};
use a7n_proto::{MachineId, Route};

use super::{Daemon, DaemonError, Instant, now};

impl Daemon {
    pub(in crate::daemon) async fn receive_from(
        &mut self,
        peer: MachineId,
        envelope: Envelope,
    ) -> Result<(), DaemonError> {
        self.poll_focus().await;
        let reason = match &envelope.body {
            Some(Body::Accept(_)) => self
                .input
                .take_reason
                .unwrap_or(a7n_ipc::FocusReason::Ended),
            Some(Body::Handover(handover)) if !handover.taken_over_by.is_empty() => {
                a7n_ipc::FocusReason::Takeover
            }
            Some(Body::Handover(_)) => a7n_ipc::FocusReason::Edge,
            _ => a7n_ipc::FocusReason::Ended,
        };
        let actions = match &envelope.body {
            Some(Body::TransferRequest(request)) => {
                if !self.files_request(peer, request) {
                    self.clipboard_request(peer, request);
                }
                return Ok(());
            }
            Some(Body::ClipboardAnnounce(wire)) => {
                if wire.send {
                    self.receive_file_offer(peer, wire);
                } else {
                    self.receive_clipboard(peer, wire);
                }
                return Ok(());
            }
            Some(Body::TransferCancel(cancel)) => {
                self.files_cancel_from(peer, cancel.transfer_id);
                return Ok(());
            }
            Some(Body::Layout(_) | Body::Settings(_) | Body::Desk(_)) => {
                return self.receive_sync_from(peer, envelope, Instant::now()).await;
            }
            Some(Body::Focus(focus)) => {
                // Without an injector there is no backend that can honour a take.
                let allow_drive = self.allow_drive(peer);
                self.input.focus.on_focus(peer, focus, allow_drive, now())
            }
            Some(Body::Accept(accept)) => self.input.focus.on_accept(peer, accept),
            Some(Body::Accepts(accepts)) => self.input.focus.on_accepts(peer, accepts.accepts),
            Some(Body::Refuse(refuse)) => self.input.focus.on_refuse(peer, refuse),
            Some(Body::Handover(handover)) if !self.input.paused => {
                if MachineId::try_from(handover.next.as_slice())
                    .is_ok_and(|next| next != self.identity.machine_id && !self.drive_peer(next))
                {
                    return Ok(());
                }
                self.input.focus.on_handover(peer, handover, now())
            }
            Some(Body::Ack(ack)) => self.input.focus.on_ack(peer, ack),
            Some(Body::Motion(motion)) => {
                if self
                    .input
                    .focus
                    .on_remote_input(peer, Route(motion.route), now())
                {
                    let delta = self
                        .input
                        .tracker
                        .apply(motion.motion_seq, motion.x, motion.y);
                    self.inject_motion(delta).await;
                }
                return Ok(());
            }
            Some(Body::Input(batch)) => {
                self.receive_input(peer, batch).await;
                return Ok(());
            }
            _ => return self.receive(envelope),
        };
        self.input_actions_because(actions, reason).await;
        self.sync_grab().await;
        Ok(())
    }

    pub(super) async fn receive_input(&mut self, peer: MachineId, batch: &InputBatch) {
        let route = Route(batch.route);
        if !self.input.focus.on_remote_input(peer, route, now()) {
            return;
        }
        let delta = self
            .input
            .tracker
            .resync(batch.motion_seq, batch.motion_x, batch.motion_y);
        self.inject_motion(delta).await;
        let mut gesture_seen = false;
        for event in &batch.events {
            if !self.input.focus.on_input_event(peer, route, event, now()) {
                continue;
            }
            if let Some(Event::Gesture(gesture)) = &event.event {
                if !std::mem::replace(&mut gesture_seen, true) {
                    self.inject_gesture(peer, *gesture).await;
                }
                continue;
            }
            let mut event = event.clone();
            if let Some(Event::Scroll(scroll)) = &mut event.event {
                self.input.scroll_scale.apply(scroll);
            }
            self.input.inject(Inject::Event(event)).await;
        }
    }

    async fn inject_motion(&mut self, delta: Option<(i32, i32)>) {
        if let Some((dx, dy)) = delta {
            let (dx, dy) = self.input.scale.apply(dx, dy);
            self.input.inject(Inject::Motion { dx, dy }).await;
        }
    }
}
