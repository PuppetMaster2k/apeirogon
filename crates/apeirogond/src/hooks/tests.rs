// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn hook_run_peer_name_keeps_arguments_literal() {
    // Arrange
    let machine = MachineId::try_from(&[1; MachineId::LEN][..]).unwrap();
    let event = Event::FocusChanged {
        from: machine,
        to: machine,
        reason: a7n_ipc::FocusReason::Switch,
    };
    let command = vec!["monitor-input".into(), "$A7N_TO_NAME".into()];
    let name = "$(rm -rf ~)";

    // Act
    let run = hook_run(&event, &command, |_| Some(name)).unwrap();

    // Assert
    assert_eq!(run.program, command[0]);
    assert_eq!(run.args, command[1..]);
    assert_eq!(run.env["A7N_TO_NAME"], name);
    assert_eq!(run.env["A7N_FROM_NAME"], name);
    assert_eq!(run.env.values().filter(|value| *value == name).count(), 2);
}

#[tokio::test]
async fn enqueue_queue_overflow_drops_newest() {
    // Arrange
    let (sender, mut receiver) = mpsc::channel(HOOK_QUEUE_CAPACITY);
    for index in 0..HOOK_QUEUE_CAPACITY {
        enqueue(
            &sender,
            hook_run(&Event::Paused, &[index.to_string()], |_| None).unwrap(),
        );
    }

    // Act
    enqueue(
        &sender,
        hook_run(&Event::Resumed, &["extra".into()], |_| None).unwrap(),
    );

    // Assert
    for index in 0..HOOK_QUEUE_CAPACITY {
        assert_eq!(receiver.try_recv().unwrap().program, index.to_string());
    }
    assert!(matches!(
        receiver.try_recv(),
        Err(mpsc::error::TryRecvError::Empty)
    ));
}

struct HangingProcess {
    kills: usize,
}

impl HookProcess for HangingProcess {
    async fn wait(&mut self) -> io::Result<ExitStatus> {
        std::future::pending().await
    }

    fn kill(&mut self) -> impl Future<Output = io::Result<()>> {
        self.kills += 1;
        std::future::ready(Ok(()))
    }
}

#[tokio::test(start_paused = true)]
async fn wait_or_kill_hanging_process_kills_after_timeout() {
    // Arrange
    let mut process = HangingProcess { kills: 0 };
    let start = Instant::now();

    // Act
    let result = wait_or_kill(&mut process).await.unwrap();

    // Assert
    assert!(result.is_none());
    assert_eq!(process.kills, 1);
    assert_eq!(start.elapsed(), HOOK_TIMEOUT);
}
