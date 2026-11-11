use crate::render::core::vulkan_app;

mod render;
mod resources;
mod window;
mod inputs;
mod math;
mod game;
mod world;
mod ui;
mod utils;


fn main() {
    let mut window = window::Window::init(1050, 650, "Voxel Game");

    window.run();
    vulkan_app::get_mut().cleanup();
}
