// SPDX-License-Identifier: GPL-3.0-or-later

/// Build a background command without opening a console window on Windows.
#[must_use]
pub fn hidden_command(program: &str) -> tokio::process::Command {
    #[cfg(windows)]
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    let command = tokio::process::Command::new(program);
    #[cfg(windows)]
    let command = {
        let mut command = command;
        command.creation_flags(CREATE_NO_WINDOW);
        command
    };
    command
}
