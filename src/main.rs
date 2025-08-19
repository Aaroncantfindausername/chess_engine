use bevy::{input_focus::InputFocus, prelude::*};
use chess_engine::gui::AgainstEngine;
use chess_engine::gui::*;
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(short, long)]
    against_engine: bool,
}

fn main() {
    let cli = Cli::parse();
    eprintln!("cli args: {:?}", cli.against_engine);
    let against_engine = cli.against_engine;
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(gui_plugin)
        .init_resource::<InputFocus>()
        .insert_resource(AgainstEngine(against_engine))
        .run();
}
