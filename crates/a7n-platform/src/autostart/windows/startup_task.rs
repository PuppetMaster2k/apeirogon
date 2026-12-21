// SPDX-License-Identifier: GPL-3.0-or-later

use std::io;
use std::path::Path;
use std::sync::OnceLock;

use ::windows::ApplicationModel::{StartupTask, StartupTaskState};
use ::windows::Win32::Foundation::{
    APPMODEL_ERROR_NO_PACKAGE, ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, WIN32_ERROR,
};
use ::windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use ::windows::core::Result as WinResult;

// Matches TaskId in packaging/msix/AppxManifest.xml.in.
const TASK_ID: &str = "ApeirogonDaemon";

pub(super) fn is_packaged() -> io::Result<bool> {
    static STATUS: OnceLock<WIN32_ERROR> = OnceLock::new();
    let status = *STATUS.get_or_init(|| {
        let mut length = 0;
        // SAFETY: length is writable; a null buffer queries only the required size.
        unsafe { GetCurrentPackageFullName(&raw mut length, None) }
    });
    match status {
        APPMODEL_ERROR_NO_PACKAGE => Ok(false),
        ERROR_INSUFFICIENT_BUFFER | ERROR_SUCCESS => Ok(true),
        error => Err(io::Error::other(::windows::core::Error::from(error))),
    }
}

fn task() -> WinResult<StartupTask> {
    StartupTask::GetAsync(&TASK_ID.into())?.join()
}

pub(super) fn enable(exe: &Path) -> io::Result<Option<&'static str>> {
    let state = task()
        .and_then(|task| task.RequestEnableAsync()?.join())
        .map_err(io::Error::other)?;
    if matches!(
        state,
        StartupTaskState::DisabledByUser | StartupTaskState::DisabledByPolicy
    ) {
        return Ok(Some(
            "Allow Apeirogon under Settings > Apps > Startup; your administrator may need to change the policy.",
        ));
    }
    super::super::start(exe)?;
    Ok(None)
}

pub(super) fn disable() -> io::Result<Option<&'static str>> {
    task()
        .and_then(|task| task.Disable())
        .map_err(io::Error::other)?;
    Ok(None)
}

pub(super) fn is_enabled() -> io::Result<bool> {
    let state = task()
        .and_then(|task| task.State())
        .map_err(io::Error::other)?;
    Ok(matches!(
        state,
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
    ))
}
