pub mod render;
pub mod state;
pub mod theme;

use std::io;
use std::panic::PanicHookInfo;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use backend_core::{Result, TrackerError, TrackerStorage, TrackerWatcher};
use crossterm::event::{self, Event, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::{CrosstermBackend, TestBackend};
use ratatui::buffer::Buffer;
use ratatui::Terminal;

pub use render::{
    locked_centered_rect, render_close_modal, render_create_modal, render_frame, render_move_modal,
    render_scaling_lock_guard, MIN_TERM_HEIGHT, MIN_TERM_WIDTH, WIDE_LAYOUT_MIN_WIDTH,
};
pub use state::{
    input_scroll_window, ActiveModal, CloseField, CloseModalState, CreateField, CreateModalState,
    ItemRow, MoveModalState, PaneFocus, ScopeRow, TuiApp,
};
pub use theme::{
    select_nebula_banner, BannerTier, NebulaBanner, AMBER_ALERT, AMBER_BRIGHT, AMBER_DARK,
    AMBER_DIM, AMBER_PRIMARY, BG_BLACK, PANEL_BG,
};

/// Renders the current [`TuiApp`] state into an off-screen [`ratatui::buffer::Buffer`]
/// at the specified `width` and `height` using [`TestBackend`].
pub fn render_to_buffer(app: &mut TuiApp, width: u16, height: u16) -> Buffer {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("TestBackend terminal initialization");
    terminal
        .draw(|frame| render_frame(frame, app))
        .expect("TestBackend draw");
    terminal.backend().buffer().clone()
}

/// Renders the current [`TuiApp`] state into a newline-separated UTF-8 string
/// representation of the terminal buffer at `(width, height)` using [`TestBackend`].
pub fn render_to_string(app: &mut TuiApp, width: u16, height: u16) -> String {
    let buf = render_to_buffer(app, width, height);
    let area = buf.area;
    let mut out = String::new();
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buf.cell((x, y)) {
                out.push_str(cell.symbol());
            }
        }
        out.push('\n');
    }
    out
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen);
}

struct TerminalCleanupGuard;

impl Drop for TerminalCleanupGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

type PanicHook = dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static;

/// RAII guard that installs a panic hook wrapper and restores the exact prior
/// hook on drop so repeated `run_tui` calls never stack wrapper closures.
struct PanicHookGuard {
    previous: Arc<Mutex<Option<Box<PanicHook>>>>,
}

impl PanicHookGuard {
    fn install<F>(on_panic: F) -> Self
    where
        F: Fn() + Sync + Send + 'static,
    {
        let previous = Arc::new(Mutex::new(Some(std::panic::take_hook())));
        let prev_for_hook = Arc::clone(&previous);
        std::panic::set_hook(Box::new(move |info| {
            on_panic();
            if let Ok(guard) = prev_for_hook.lock() {
                if let Some(ref hook) = *guard {
                    hook(info);
                }
            }
        }));
        Self { previous }
    }
}

impl Drop for PanicHookGuard {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        if let Ok(mut guard) = self.previous.lock() {
            if let Some(prev_hook) = guard.take() {
                std::panic::set_hook(prev_hook);
            }
        }
    }
}

/// Launches the interactive retro Amber-on-Black TUI in the active terminal.
pub fn run_tui(storage: TrackerStorage, cwd: Option<PathBuf>) -> Result<()> {
    let mut app = TuiApp::new(storage, cwd)?;
    let watch = match TrackerWatcher::start(app.storage.clone()) {
        Ok(pair) => Some(pair),
        Err(err) => {
            app.status_message = Some(format!("Live reload unavailable: {err}"));
            None
        }
    };

    // Restore the terminal before the previous panic hook runs; otherwise the panic
    // text is printed into the alternate screen and lost, leaving the shell in raw mode.
    // The guard restores the exact prior hook when run_tui exits (normally or via error).
    let _panic_guard = PanicHookGuard::install(restore_terminal);

    enable_raw_mode().map_err(|source| TrackerError::Io {
        path: PathBuf::from("/dev/tty"),
        source,
    })?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).map_err(|source| TrackerError::Io {
        path: PathBuf::from("/dev/tty"),
        source,
    })?;
    let _guard = TerminalCleanupGuard;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).map_err(|source| TrackerError::Io {
        path: PathBuf::from("/dev/tty"),
        source,
    })?;

    loop {
        if let Some((_, ref rx)) = watch {
            let mut any_event = false;
            let mut reconcile_err = None;
            while let Ok(ev) = rx.try_recv() {
                any_event = true;
                if let Some(e) = ev.reconcile_error {
                    reconcile_err = Some(e);
                }
            }
            if any_event {
                if let Err(err) = app.refresh() {
                    app.status_message = Some(format!("Error: {err}"));
                }
                if let Some(e) = reconcile_err {
                    app.status_message = Some(format!("Reconcile error: {e}"));
                }
            }
        }

        terminal
            .draw(|frame| render_frame(frame, &mut app))
            .map_err(|source| TrackerError::Io {
                path: PathBuf::from("/dev/tty"),
                source,
            })?;

        if app.should_quit {
            break;
        }

        if event::poll(Duration::from_millis(250)).map_err(|source| TrackerError::Io {
            path: PathBuf::from("/dev/tty"),
            source,
        })? {
            if let Event::Key(key) = event::read().map_err(|source| TrackerError::Io {
                path: PathBuf::from("/dev/tty"),
                source,
            })? {
                if key.kind == KeyEventKind::Press {
                    if let Err(err) = app.handle_key(key) {
                        app.status_message = Some(format!("Error: {err}"));
                    }
                }
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::PanicHookGuard;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    static PANIC_HOOK_TEST_LOCK: Mutex<()> = Mutex::new(());

    struct RestoreOriginal(Option<Box<super::PanicHook>>);
    impl Drop for RestoreOriginal {
        fn drop(&mut self) {
            if let Some(orig) = self.0.take() {
                std::panic::set_hook(orig);
            }
        }
    }

    #[test]
    fn panic_hook_guard_restores_previous_hook_without_stacking() {
        let _test_lock = PANIC_HOOK_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        // Save the test harness's original hook and ensure it is always restored.
        let _restore_orig = RestoreOriginal(Some(std::panic::take_hook()));

        let sentinel_calls = Arc::new(AtomicUsize::new(0));
        let sentinel_clone = Arc::clone(&sentinel_calls);
        std::panic::set_hook(Box::new(move |_| {
            sentinel_clone.fetch_add(1, Ordering::SeqCst);
        }));

        let wrapper_calls = Arc::new(AtomicUsize::new(0));
        {
            let wc = Arc::clone(&wrapper_calls);
            let _guard = PanicHookGuard::install(move || {
                wc.fetch_add(1, Ordering::SeqCst);
            });
            let _ = std::panic::catch_unwind(|| panic!("inside first guard"));
            assert_eq!(wrapper_calls.load(Ordering::SeqCst), 1);
            assert_eq!(sentinel_calls.load(Ordering::SeqCst), 1);
        }

        // After drop, wrapper must not fire; sentinel must still be active.
        let _ = std::panic::catch_unwind(|| panic!("after first guard dropped"));
        assert_eq!(wrapper_calls.load(Ordering::SeqCst), 1);
        assert_eq!(sentinel_calls.load(Ordering::SeqCst), 2);

        // Second install/drop cycle must not stack on the first wrapper.
        let second_calls = Arc::new(AtomicUsize::new(0));
        {
            let sc = Arc::clone(&second_calls);
            let _guard = PanicHookGuard::install(move || {
                sc.fetch_add(1, Ordering::SeqCst);
            });
            let _ = std::panic::catch_unwind(|| panic!("inside second guard"));
            assert_eq!(wrapper_calls.load(Ordering::SeqCst), 1);
            assert_eq!(second_calls.load(Ordering::SeqCst), 1);
            assert_eq!(sentinel_calls.load(Ordering::SeqCst), 3);
        }

        let _ = std::panic::catch_unwind(|| panic!("after second guard dropped"));
        assert_eq!(wrapper_calls.load(Ordering::SeqCst), 1);
        assert_eq!(second_calls.load(Ordering::SeqCst), 1);
        assert_eq!(sentinel_calls.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn panic_hook_guard_does_not_abort_when_dropped_during_unwind() {
        let _test_lock = PANIC_HOOK_TEST_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let _restore_orig = RestoreOriginal(Some(std::panic::take_hook()));

        std::panic::set_hook(Box::new(|_| {}));

        let on_panic_calls = Arc::new(AtomicUsize::new(0));
        let on_panic_clone = Arc::clone(&on_panic_calls);

        let result = std::panic::catch_unwind(move || {
            let _guard = PanicHookGuard::install(move || {
                on_panic_clone.fetch_add(1, Ordering::SeqCst);
            });
            panic!("simulated panic while PanicHookGuard is live");
        });

        assert!(
            result.is_err(),
            "catch_unwind must observe the panic cleanly without aborting"
        );
        assert_eq!(
            on_panic_calls.load(Ordering::SeqCst),
            1,
            "on_panic callback must have run once before unwinding"
        );
    }
}
