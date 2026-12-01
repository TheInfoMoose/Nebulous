use std::io::{IsTerminal, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;

/// Default timeout for system clipboard calls before falling back to OSC 52.
pub const DEFAULT_CLIPBOARD_TIMEOUT: Duration = Duration::from_millis(500);

/// Clipboard mechanism that succeeded when copying text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyMethod {
    System,
    Osc52,
}

/// Formats `text` as an OSC 52 clipboard escape sequence.
pub fn osc52_sequence(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", STANDARD.encode(text.as_bytes()))
}

/// Copies `text` via a bounded worker thread executing `system_copy`, falling back to OSC 52
/// via `osc52_writer` if the backend errors, disconnects, or exceeds `timeout`.
pub fn copy_text_with_timeout<F, W>(
    text: &str,
    timeout: Duration,
    system_copy: F,
    osc52_writer: Option<&mut W>,
) -> Result<CopyMethod, String>
where
    F: FnOnce(String) -> Result<(), String> + Send + 'static,
    W: Write,
{
    let (tx, rx) = mpsc::channel();
    let owned = text.to_owned();
    let spawn_result = thread::Builder::new()
        .name("neb-clipboard".to_string())
        .spawn(move || {
            let _ = tx.send(system_copy(owned));
        });

    let failure_reason = match spawn_result {
        Ok(_handle) => match rx.recv_timeout(timeout) {
            Ok(Ok(())) => return Ok(CopyMethod::System),
            Ok(Err(err)) => err,
            Err(RecvTimeoutError::Timeout) => {
                format!(
                    "clipboard operation timed out after {}ms",
                    timeout.as_millis()
                )
            }
            Err(RecvTimeoutError::Disconnected) => "clipboard worker disconnected".to_string(),
        },
        Err(err) => format!("failed to spawn clipboard worker: {err}"),
    };

    if let Some(writer) = osc52_writer {
        let seq = osc52_sequence(text);
        if writer
            .write_all(seq.as_bytes())
            .and_then(|()| writer.flush())
            .is_ok()
        {
            return Ok(CopyMethod::Osc52);
        }
    }

    Err(failure_reason)
}

/// Copies `text` via `arboard`, falling back to OSC 52 on `stderr` when `stderr` is a terminal.
pub fn copy_text(text: &str) -> Result<CopyMethod, String> {
    let mut stderr = std::io::stderr();
    let osc52_writer = if stderr.is_terminal() {
        Some(&mut stderr)
    } else {
        None
    };

    copy_text_with_timeout(
        text,
        DEFAULT_CLIPBOARD_TIMEOUT,
        |owned| {
            arboard::Clipboard::new()
                .and_then(|mut cb| cb.set_text(owned))
                .map_err(|err| err.to_string())
        },
        osc52_writer,
    )
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[test]
    fn test_osc52_sequence() {
        assert_eq!(osc52_sequence("hi"), "\x1b]52;c;aGk=\x07");
    }

    #[test]
    fn copy_text_with_timeout_bounds_stalled_backend() {
        let start = Instant::now();
        let result = copy_text_with_timeout(
            "hello",
            Duration::from_millis(50),
            |_text| {
                thread::sleep(Duration::from_secs(2));
                Ok(())
            },
            None::<&mut Vec<u8>>,
        );
        let elapsed = start.elapsed();

        let err = result.expect_err("stalled clipboard backend should time out");
        assert!(
            err.contains("timed out"),
            "expected timeout error message, got: {err}"
        );
        assert!(
            elapsed < Duration::from_millis(500),
            "expected timeout to return in under 500ms, took {elapsed:?}"
        );
    }

    #[test]
    fn copy_text_with_timeout_falls_back_to_osc52_on_timeout() {
        let mut buf = Vec::new();
        let result = copy_text_with_timeout(
            "hello",
            Duration::from_millis(50),
            |_text| {
                thread::sleep(Duration::from_secs(2));
                Ok(())
            },
            Some(&mut buf),
        );

        assert_eq!(result, Ok(CopyMethod::Osc52));
        assert_eq!(buf, osc52_sequence("hello").into_bytes());
    }
}
