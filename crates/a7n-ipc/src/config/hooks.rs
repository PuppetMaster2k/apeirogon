// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Config, ConfigError};
use crate::Event;

impl Config {
    pub(super) fn validate_hooks(&self) -> Result<(), ConfigError> {
        for (event, command) in &self.hooks {
            if event == "lagged" || !Event::KINDS.contains(&event.as_str()) {
                return Err(ConfigError::Invalid(format!(
                    "hooks.{event} is not a hookable event"
                )));
            }
            if command.is_empty() {
                return Err(ConfigError::Invalid(format!(
                    "hooks.{event} must contain a program"
                )));
            }
        }
        Ok(())
    }

    pub(super) fn set_hook(&mut self, event: &str, value: &str) {
        if value.is_empty() {
            self.hooks.remove(event);
        } else {
            self.hooks.insert(
                event.into(),
                value.split(',').map(|arg| arg.trim().into()).collect(),
            );
        }
    }
}
