//! Janela do xKairo64.

mod debugger;

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use gpui::{App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use xkairo64::host::file::load_program;

use crate::debugger::Debugger;

const USAGE: &str = "uso: xkairo64-gui <arquivo>";

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [path] = args.as_slice() else {
        return fail(USAGE, 2);
    };
    // Os erros de carga saem antes de existir janela.
    match load_program(Path::new(path)) {
        Ok(program) => open(program),
        Err(error) => fail(&error.to_string(), 1),
    }
}

fn fail(message: &str, code: u8) -> ExitCode {
    let _ = writeln!(io::stderr(), "{message}");
    ExitCode::from(code)
}

fn open(program: Vec<u8>) -> ExitCode {
    application().run(move |cx: &mut App| {
        // Sem isto o processo continuaria vivo depois de a janela ser fechada.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(900.), px(700.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("xKairo64".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| cx.new(|_| Debugger::new(program)))
            .detach_and_log_err(cx);
        cx.activate(true);
    });
    ExitCode::SUCCESS
}
