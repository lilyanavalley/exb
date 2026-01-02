

//! Game project.

use fyrox::{
    core::pool::Handle, core::visitor::prelude::*, core::reflect::prelude::*,
    event::Event,
    gui::message::UiMessage,
    plugin::{Plugin, PluginContext, PluginRegistrationContext},
    scene::Scene,
};
use std::{path::Path, process::exit};
pub use fyrox;


mod director;
pub use director::*;

mod player;
pub use player::*;

mod example;
pub use example::*;


#[derive(Default, Visit, Reflect, Debug)]
pub struct Game {
    
    scene: Handle<Scene>,
    // player_controller: Option<Handle<PlayerController>>,

}

impl Plugin for Game {

    fn register(&self, _context: PluginRegistrationContext) {
        // Register your scripts here.
        _context.serialization_context.script_constructors.add::<PlayerController>("Player Controller");
    }
    
    fn init(&mut self, scene_path: Option<&str>, context: PluginContext) {
        context
            .async_scene_loader
            .request(scene_path.unwrap_or("data/scene.rgs"));
    }

    fn on_deinit(&mut self, _context: PluginContext) {
        // Do a cleanup here.
    }

    fn update(&mut self, _context: &mut PluginContext) {
        // Add your global update code here.
    }

    fn on_os_event(
        &mut self,
        _event: &Event<()>,
        _context: PluginContext,
    ) {
        // Do something on OS event here.

        if let Event::WindowEvent { event, .. } = _event {
            use fyrox::event::WindowEvent;
            match event {
                WindowEvent::CloseRequested => exit(0),
                WindowEvent::KeyboardInput { device_id, event, is_synthetic, .. } => {
                    // Handle global keyboard input here if needed.
                    // TODO: replace with proper input mapping + handling

                },
                WindowEvent::MouseWheel { delta, .. } => {
                    // Handle global mouse wheel input here if needed.
                },
                WindowEvent::MouseInput { state, button, .. } => {
                    // Handle global mouse button input here if needed.
                },
                WindowEvent::Focused(focused) => {
                    // Handle window focus change if needed.
                },
                WindowEvent::Resized(new_size) => {
                    // Handle window resize if needed.
                },
                WindowEvent::CursorMoved { position, .. } => {
                    // Handle cursor movement if needed.
                },
                WindowEvent::CursorEntered { .. } => {
                    // Handle cursor enter if needed.
                },
                WindowEvent::CursorLeft { .. } => {
                    // Handle cursor leave if needed.
                },
                _ => {}
            }
        }

    }

    fn on_ui_message(
        &mut self,
        _context: &mut PluginContext,
        _message: &UiMessage,
    ) {
        // Handle UI events here.
    }

    fn on_scene_begin_loading(&mut self, _path: &Path, ctx: &mut PluginContext) {
        if self.scene.is_some() {
            ctx.scenes.remove(self.scene);
        }
    }

    fn on_scene_loaded(
        &mut self,
        _path: &Path,
        scene: Handle<Scene>,
        _data: &[u8],
        _context: &mut PluginContext,
    ) {
        self.scene = scene;
    }
    
}
