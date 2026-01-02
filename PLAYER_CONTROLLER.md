# 3D Player Gimbal Controller

This module provides a comprehensive 3D player controller system with gimbal-based camera controls for use with the Fyrox game engine. The system is designed to be platform-agnostic and supports both keyboard/mouse and gamepad inputs.

## Features

### ✨ **Platform-Agnostic Input System**
- Separate input handling from player logic
- Support for keyboard, mouse, and gamepad inputs
- Easy to extend for custom input devices
- Smooth input interpolation and filtering

### 🎮 **3D Movement System**
- Character movement based on camera orientation
- Diagonal movement normalization
- Configurable movement speed and smoothing
- Jump mechanics with ground detection

### 📷 **Gimbal-Based Camera System**
- Third-person camera with smooth following
- Pitch and yaw rotation with configurable limits
- Smooth camera interpolation
- Configurable camera distance and height offset
- No gimbal lock issues

### 🎯 **Controller Support**
- Full analog stick support
- Configurable sensitivity for different input types
- Ability to combine keyboard and controller inputs
- Deadzone handling built-in

## Architecture

### Components

1. **`PlayerController`** - Main component that handles player movement and camera
2. **`InputManager`** - Platform-agnostic input abstraction layer  
3. **`InputState`** - Current input state container
4. **`InputVector3`** - 3D input vector helper

### Key Design Principles

- **Separation of Concerns**: Input handling is separate from player logic
- **Modularity**: Each component can be used independently
- **Extensibility**: Easy to add new input sources or modify behavior
- **Performance**: Efficient update loops with minimal allocations

## Usage

### Basic Setup

```rust
use fyrox::core::pool::Handle;
use fyrox::scene::node::Node;
use game::{PlayerController, InputManager};

// Create the player controller with camera and player body handles
let player_controller = PlayerController::new(camera_handle, player_body_handle);

// In your update loop
player_controller.update(scene, dt);
```

### Input Handling

#### Keyboard Input
```rust
// Update keyboard input (call from your input handler)
player_controller.update_keyboard_input(
    forward,  // W key
    backward, // S key  
    left,     // A key
    right,    // D key
    jump      // Space key
);
```

#### Mouse Look
```rust
// Update mouse look (call from your mouse handler)  
player_controller.update_mouse_input(mouse_delta_x, mouse_delta_y, dt);
```

#### Gamepad Input
```rust
// Add controller input (call from your gamepad handler)
player_controller.add_controller_input(
    (left_stick_x, left_stick_y),    // Movement
    (right_stick_x, right_stick_y),  // Looking
    jump_button_pressed,              // Jump
    dt
);
```

### Customization

#### Movement Parameters
```rust
let mut controller = PlayerController::new(camera, player_body);

// Customize movement
controller.movement_speed = 8.0;        // Units per second
controller.jump_force = 10.0;           // Jump velocity
controller.ground_check_distance = 0.2; // Ground detection range
```

#### Camera Parameters
```rust
// Customize camera behavior
controller.camera_distance = 5.0;           // Distance from player
controller.camera_height_offset = 1.5;      // Height above player
controller.max_pitch = 89.0f32.to_radians(); // Max look up/down angle
```

#### Input Sensitivity
```rust
if let Some(ref mut input_manager) = controller.input_manager {
    input_manager.mouse_sensitivity = 0.15;      // Mouse look speed
    input_manager.controller_sensitivity = 2.5;  // Gamepad look speed
    input_manager.movement_smoothing = 15.0;     // Movement responsiveness
    input_manager.look_smoothing = 20.0;         // Look responsiveness
}
```

### Integration with Fyrox Scripts

The `PlayerController` implements `ScriptTrait`, so it can be used as a Fyrox script:

```rust
// Register in your plugin
impl Plugin for Game {
    fn register(&self, context: PluginRegistrationContext) {
        context.serialization_context.script_constructors
            .add::<PlayerController>("Player Controller");
    }
}
```

## Input Actions

The system supports the following input actions:

| Action | Keyboard | Gamepad |
|--------|----------|---------|
| Move Forward | W | Left Stick ↑ |
| Move Backward | S | Left Stick ↓ |
| Move Left | A | Left Stick ← |
| Move Right | D | Left Stick → |
| Jump | Space | Button (configurable) |
| Look Horizontal | Mouse X | Right Stick X |
| Look Vertical | Mouse Y | Right Stick Y |

## Advanced Features

### Ground Detection
The system includes basic ground detection for jump mechanics. You can extend this with proper ray-casting:

```rust
fn check_ground_with_raycast(&mut self, scene: &Scene) {
    // Implement proper ray-casting here
    // Use scene.graph.physics.cast_ray() when available
}
```

### Custom Input Sources
Extend the `InputManager` to support additional input devices:

```rust
impl InputManager {
    pub fn add_vr_input(&mut self, hand_position: Vector3<f32>) {
        // Handle VR controller input
    }
    
    pub fn add_touch_input(&mut self, touch_delta: (f32, f32)) {
        // Handle mobile touch input  
    }
}
```

### Multiple Players
The system supports multiple player instances:

```rust
let player1 = PlayerController::new(camera1, body1);
let player2 = PlayerController::new(camera2, body2);

// Update both players
player1.update(scene, dt);
player2.update(scene, dt);
```

## Performance Notes

- The system uses smooth interpolation which is frame-rate independent
- Input processing is optimized for minimal allocations
- Camera updates only occur when the player moves or rotates
- Ground checking uses a simple Y-coordinate check (extend with ray-casting for production)

## Future Enhancements

- **Physics Integration**: Full integration with Fyrox's physics system
- **Animation Support**: Blend tree integration for character animations
- **State Machine**: Player state management (idle, walking, jumping, etc.)
- **Networking**: Support for networked multiplayer
- **Mobile Support**: Touch screen controls for mobile platforms
- **VR Support**: VR controller integration
- **AI Integration**: Support for AI-controlled players using the same system

## Example Implementation

See `example.rs` for a complete implementation example showing:
- Basic setup and initialization
- Input handling integration
- Parameter customization
- Integration with game loops

This system provides a solid foundation for 3D character controllers in Fyrox games while maintaining flexibility for future enhancements and platform-specific customizations.
