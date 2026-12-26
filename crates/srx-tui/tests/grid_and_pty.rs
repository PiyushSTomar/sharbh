//! Cell-grid `TestBackend` assertions and Unix real-PTY `AlacrittyVtBackend` smoke tests.

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use srx_tui::{LayoutMode, TuiApp, TuiPane, render_app};

fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
    let buf = terminal.backend().buffer();
    let mut out = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

#[test]
fn test_backend_grid_80x24_and_120x40_render_panes_and_scrub_secrets() {
    let mut app = TuiApp::new().with_layout_mode(LayoutMode::Full);
    app.chat_lines
        .push("token sk-proj-topsecret999999".to_owned());
    app.active_pane = TuiPane::ChatPty;

    for (cols, rows) in [(80u16, 24u16), (120u16, 40u16)] {
        let backend = TestBackend::new(cols, rows);
        let mut terminal = match Terminal::new(backend) {
            Ok(t) => t,
            Err(e) => match e {},
        };
        match terminal.draw(|f| render_app(f, &app)) {
            Ok(_) => {}
            Err(e) => match e {},
        }
        let buf = terminal.backend().buffer();
        assert_eq!(buf.area.width, cols);
        assert_eq!(buf.area.height, rows);

        let text = buffer_text(&terminal);
        assert!(
            text.contains(TuiPane::ChatPty.title()),
            "missing chat pane title at {cols}x{rows}"
        );
        assert!(
            text.contains("[REDACTED:SRX]"),
            "missing redacted marker at {cols}x{rows}"
        );
        assert!(
            !text.contains("sk-proj-topsecret999999"),
            "raw secret leaked at {cols}x{rows}"
        );
    }
}

#[cfg(unix)]
mod unix_pty_tests {
    use srx_proto::SeqId;
    use srx_pty::{
        AlacrittyBackendFactory, AlacrittyVtBackend, GridSize, VtBackend, VtBackendFactory,
    };
    use srx_pty_sys::{SpawnPtyRequest, SpawnedPty, resize_pty, spawn_pty, terminate_group};
    use std::collections::BTreeMap;
    use std::fs::File;
    use std::io::{Read, Write};
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    struct PtyGuard {
        pty: Option<SpawnedPty>,
    }

    impl PtyGuard {
        fn master_file(&self) -> Result<File, Box<dyn std::error::Error>> {
            let Some(ref spawned) = self.pty else {
                return Err("pty already dropped".into());
            };
            Ok(File::from(spawned.master.try_clone()?))
        }

        fn resize(&self, cols: u16, rows: u16) -> Result<(), Box<dyn std::error::Error>> {
            let Some(ref spawned) = self.pty else {
                return Err("pty already dropped".into());
            };
            resize_pty(&spawned.master, cols, rows, 8, 16)?;
            Ok(())
        }
    }

    impl Drop for PtyGuard {
        fn drop(&mut self) {
            if let Some(spawned) = self.pty.take() {
                let _ = terminate_group(spawned.pgid, 200);
                drop(spawned);
            }
        }
    }

    fn new_vt(cols: u16, rows: u16) -> Result<AlacrittyVtBackend, Box<dyn std::error::Error>> {
        let factory = AlacrittyBackendFactory {
            session_cookie: [0x11u8; 16],
            hmac_key: [0x22u8; 32],
        };
        Ok(factory.build(GridSize {
            cols,
            rows,
            cell_width_px: 8,
            cell_height_px: 16,
        })?)
    }

    type SpawnResult = Result<(PtyGuard, mpsc::Receiver<Vec<u8>>), Box<dyn std::error::Error>>;

    fn spawn_sh_and_reader(args: &[&str], cols: u16, rows: u16) -> SpawnResult {
        let mut env = BTreeMap::new();
        env.insert("TERM".to_owned(), "xterm-256color".to_owned());
        env.insert("PATH".to_owned(), "/usr/bin:/bin".to_owned());
        let spawned = spawn_pty(&SpawnPtyRequest {
            program: "/bin/sh".to_owned(),
            args: args.iter().map(|s| (*s).to_owned()).collect(),
            cwd: "/tmp".to_owned(),
            env,
            cols,
            rows,
            cell_width_px: 8,
            cell_height_px: 16,
        })?;
        let mut reader = File::from(spawned.master.try_clone()?);
        let (tx, rx) = mpsc::channel();
        let _ = thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
        Ok((PtyGuard { pty: Some(spawned) }, rx))
    }

    fn wait_for_grid(
        vt: &mut AlacrittyVtBackend,
        rx: &mpsc::Receiver<Vec<u8>>,
        timeout: Duration,
        predicate: impl Fn(&str) -> bool,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let deadline = Instant::now() + timeout;
        let mut last = String::new();
        let mut seq = 1u64;
        while Instant::now() < deadline {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let wait = remaining.min(Duration::from_millis(50));
            if let Ok(chunk) = rx.recv_timeout(wait) {
                let _ = vt.advance(&chunk, chunk.len())?;
                while let Ok(more) = rx.try_recv() {
                    let _ = vt.advance(&more, more.len())?;
                }
                let snap = vt.snapshot(SeqId(seq), 1024 * 1024)?;
                seq = seq.saturating_add(1);
                last = snap.visible_lines.join("\n");
                if predicate(&last) {
                    return Ok(last);
                }
            }
        }
        Err(format!("predicate not met within {timeout:?}; last grid:\n{last}").into())
    }

    #[test]
    fn pty_echo_80x24() -> Result<(), Box<dyn std::error::Error>> {
        let mut vt = new_vt(80, 24)?;
        let (_guard, rx) = spawn_sh_and_reader(&["-c", "printf 'SRX_PTY_OK\\r\\n'"], 80, 24)?;
        let grid = wait_for_grid(&mut vt, &rx, Duration::from_secs(5), |g| {
            g.contains("SRX_PTY_OK")
        })?;
        assert!(grid.contains("SRX_PTY_OK"));
        Ok(())
    }

    #[test]
    fn pty_resize_120x40() -> Result<(), Box<dyn std::error::Error>> {
        let mut vt = new_vt(80, 24)?;
        let (guard, rx) = spawn_sh_and_reader(&[], 80, 24)?;
        guard.resize(120, 40)?;
        let _ = vt.resize(GridSize {
            cols: 120,
            rows: 40,
            cell_width_px: 8,
            cell_height_px: 16,
        })?;
        let mut writer = guard.master_file()?;
        writer.write_all(b"stty size; exit\n")?;
        writer.flush()?;
        let grid = wait_for_grid(&mut vt, &rx, Duration::from_secs(5), |g| {
            g.contains("40 120")
        })?;
        assert!(grid.contains("40 120"), "expected 40 120 in grid:\n{grid}");
        Ok(())
    }

    #[test]
    fn pty_ansi_clear() -> Result<(), Box<dyn std::error::Error>> {
        let mut vt = new_vt(80, 24)?;
        let (_guard, rx) = spawn_sh_and_reader(
            &[
                "-c",
                "printf 'OLD_MARKER\\r\\n\\033[2J\\033[HNEW_MARKER\\r\\n'",
            ],
            80,
            24,
        )?;
        let grid = wait_for_grid(&mut vt, &rx, Duration::from_secs(5), |g| {
            g.contains("NEW_MARKER")
        })?;
        assert!(grid.contains("NEW_MARKER"));
        assert!(
            !grid.contains("OLD_MARKER"),
            "OLD_MARKER survived ANSI clear:\n{grid}"
        );
        Ok(())
    }
}
