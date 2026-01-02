// Example of how to use the PlayerController

use crate::player::*;
use fyrox::{
    core::pool::Handle,
    scene::{node::Node, Scene},
};

/// Example usage of the PlayerController
/// 
/// This demonstrates how to integrate the player controller into your game
/// and handle input from different sources (keyboard, gamepad, etc.)
pub struct GameExample {
    player_controller: PlayerController,
}

impl GameExample {
    pub fn new(camera_handle: Handle<Node>, player_body_handle: Handle<Node>) -> Self {
        // Create a player controller with the camera and player body handles
        let player_controller = PlayerController::new(camera_handle, player_body_handle);
        
        Self {
            player_controller,
        }
    }

    /// Update method that would be called from your main game loop
    pub fn update(&mut self, scene: &mut Scene, dt: f32) {
        // Example keyboard input handling
        // In a real game, you'd get these from your input system
        let forward = false; // W key pressed
        let backward = false; // S key pressed
        let left = false; // A key pressed
        let right = false; // D key pressed
        let jump = false; // Space key pressed

        // Update keyboard input
        self.player_controller.update_keyboard_input(forward, backward, left, right, jump);

        // Example mouse look input
        // These would come from your mouse input handler
        let mouse_delta_x = 0.0; // Mouse X movement
        let mouse_delta_y = 0.0; // Mouse Y movement
        
        self.player_controller.update_mouse_input(mouse_delta_x, mouse_delta_y, dt);

        // Example controller input (if you have gamepad support)
        // These values would come from your gamepad API
        let left_stick = (0.0, 0.0); // Left stick X, Y values (-1.0 to 1.0)
        let right_stick = (0.0, 0.0); // Right stick X, Y values (-1.0 to 1.0)
        let jump_button = false; // Controller jump button pressed

        self.player_controller.add_controller_input(left_stick, right_stick, jump_button, dt);

        // Update the player controller (this handles all the movement and camera logic)
        self.player_controller.update(scene, dt);
    }

    /// Get access to the player controller for customization
    pub fn get_player_controller(&mut self) -> &mut PlayerController {
        &mut self.player_controller
    }
}

/// Configuration example for customizing player behavior
pub fn setup_custom_player_controller(camera: Handle<Node>, player_body: Handle<Node>) -> PlayerController {
    let mut controller = PlayerController::new(camera, player_body);
    
    // Customize movement parameters
    controller.movement_speed = 8.0; // Faster movement
    controller.jump_force = 10.0; // Higher jumps
    
    // Customize camera parameters
    controller.camera_distance = 3.0; // Closer third-person camera
    controller.camera_height_offset = 2.0; // Higher camera position
    controller.max_pitch = 75.0f32.to_radians(); // Less vertical look range
    
    // Customize input manager if needed
    if let Some(ref mut input_manager) = controller.input_manager {
        input_manager.mouse_sensitivity = 0.15; // Higher mouse sensitivity
        input_manager.controller_sensitivity = 2.5; // Higher controller sensitivity
        input_manager.movement_smoothing = 15.0; // More responsive movement
        input_manager.look_smoothing = 20.0; // More responsive looking
    }
    
    controller
}
