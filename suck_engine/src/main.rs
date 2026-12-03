mod project;
mod scene;
mod editor;
mod renderer;

mod app;
mod structs;
mod components;
mod math;
mod assets;

fn main() -> anyhow::Result<()> {
    app::App::run()
}