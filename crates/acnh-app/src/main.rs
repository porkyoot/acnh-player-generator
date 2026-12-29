//! `acnh-wardrobe` desktop 3D Player Wardrobe Explorer & Rigged GLB Exporter binary entrypoint.

mod camera;
mod cli;
mod fonts;
mod gpu;
mod gui_runner;
mod state;
mod state_persistence;
mod state_types;
mod theme_adapter;
mod ui;
mod ui_capture;
mod ui_capture_overrides;

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;

use crate::cli::{CliArgs, CliCommand, ExportCliOpts, run_headless_export};
use crate::gui_runner::run_studio_gui;
use crate::ui_capture::{RenderUiCliOpts, run_headless_ui_render};

fn main() -> ExitCode {
    let args = CliArgs::parse();
    match execute_cli(args) {
        Ok(Some(msg)) => {
            let _ = writeln!(std::io::stdout(), "{msg}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(err_msg) => {
            let _ = writeln!(std::io::stderr(), "acnh-wardrobe error: {err_msg}");
            ExitCode::FAILURE
        }
    }
}

fn execute_cli(args: CliArgs) -> Result<Option<String>, String> {
    match args.command {
        Some(CliCommand::Export(opts)) => {
            let export_opts: &ExportCliOpts = &opts;
            run_headless_export(&args.dump_dir, export_opts)
                .map(Some)
                .map_err(|e| e.to_string())
        }
        Some(CliCommand::RenderUi(opts)) => {
            let ui_opts: &RenderUiCliOpts = &opts;
            run_headless_ui_render(args.dump_dir, ui_opts)
                .map(Some)
                .map_err(|e| e.to_string())
        }
        None => run_studio_gui(args.dump_dir)
            .map(|()| None)
            .map_err(|e| e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parser_handles_gui_default_and_headless_export_flags() {
        let gui = CliArgs::try_parse_from(["acnh-wardrobe", "--dump-dir", "ACNH2.0"]);
        assert!(gui.is_ok());
        if let Ok(parsed) = gui {
            assert!(parsed.command.is_none());
            assert_eq!(parsed.dump_dir.to_string_lossy(), "ACNH2.0");
        }

        let exp = CliArgs::try_parse_from([
            "acnh-wardrobe",
            "export",
            "--hair",
            "PlayerHair00",
            "--out",
            "exports/test.glb",
        ]);
        assert!(exp.is_ok());
        if let Ok(parsed) = exp {
            assert!(matches!(parsed.command, Some(CliCommand::Export(_))));
        }
    }
}
