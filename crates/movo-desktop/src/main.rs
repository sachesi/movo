use meridian_toolkit::prelude::*;
use movo::APP_ID;
use movo::app::MovoApp;
use movo::i18n::CATALOG;
use movo::message::Message;
use std::process::ExitCode;

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(tracing_subscriber::filter::LevelFilter::WARN.into())
                .from_env_lossy(),
        )
        .with_writer(std::io::stderr)
        .init();

    let about = about!()
        .icon(APP_ID)
        .name("Movo")
        .developer("sachesi")
        .website("https://github.com/sachesi/movo")
        .issues("https://github.com/sachesi/movo/issues")
        .comments(CATALOG.text("app-summary", &[]));

    Program::new(APP_ID)
        .name("Movo")
        .size(1160, 760)
        .min_size(360, 520)
        .keeps_running()
        .about(about)
        .on_started(Message::WindowShow(None))
        .run(MovoApp::new)
}
