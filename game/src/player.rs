use fyrox::{
    core::{
        algebra::{UnitQuaternion, Vector3},
        pool::Handle,
        reflect::prelude::*,
        type_traits::prelude::*,
        uuid::{Uuid, uuid}, 
        visitor::prelude::*
    },
    scene::{
        Scene,
        camera,
        node::Node,
        rigidbody::RigidBody
    },
    script::{ScriptContext, ScriptDeinitContext, ScriptTrait},
};

/// Input actions that can be performed by the player
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputAction {
    MoveForward,
    MoveBackward,
    MoveLeft,
    MoveRight,
    Jump,
    LookHorizontal,
    LookVertical,
}

/// Represents a 3D input vector (for movement/look)
#[derive(Debug, Clone, Copy, Default)]
pub struct InputVector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl InputVector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn to_vector3(&self) -> Vector3<f32> {
        Vector3::new(self.x, self.y, self.z)
    }

    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalized(&self) -> Self {
        let mag = self.magnitude();
        if mag > 0.0 {
            Self::new(self.x / mag, self.y / mag, self.z / mag)
        } else {
            *self
        }
    }
}

/// Input state for the player
#[derive(Debug, Default, Clone)]
pub struct InputState {
    /// Movement input (normalized -1.0 to 1.0 in each axis)
    pub movement: InputVector3,
    /// Look input (mouse delta or analog stick input)
    pub look_delta: InputVector3,
    /// Jump action
    pub jump: bool,
    /// Jump was just pressed this frame
    pub jump_pressed: bool,
}

/// Platform-agnostic input manager
/// This abstracts input handling from different sources (keyboard, gamepad, etc.)
#[derive(Debug, Default, Visit, Reflect, Clone)]
pub struct InputManager {
    /// Current input state
    #[visit(skip)]
    #[reflect(hidden)]
    pub state: InputState,
    
    /// Previous input state for detecting input changes
    #[visit(skip)]
    #[reflect(hidden)]
    prev_state: InputState,
    
    /// Mouse sensitivity
    pub mouse_sensitivity: f32,
    
    /// Controller sensitivity
    pub controller_sensitivity: f32,
    
    /// Movement smoothing factor
    pub movement_smoothing: f32,
    
    /// Look smoothing factor
    pub look_smoothing: f32,
}

impl InputManager {
    pub fn new() -> Self {
        Self {
            state: InputState::default(),
            prev_state: InputState::default(),
            mouse_sensitivity: 0.1,
            controller_sensitivity: 2.0,
            movement_smoothing: 10.0,
            look_smoothing: 15.0,
        }
    }

    /// Update input state with keyboard input
    /// Call this from your game's input handling system
    pub fn update_keyboard(&mut self, forward: bool, backward: bool, left: bool, right: bool, jump: bool) {
        // Store previous state for jump detection
        self.prev_state.jump = self.state.jump;

        // Update movement input
        let mut movement = InputVector3::default();
        
        if forward {
            movement.z -= 1.0;
        }
        if backward {
            movement.z += 1.0;
        }
        if left {
            movement.x -= 1.0;
        }
        if right {
            movement.x += 1.0;
        }

        // Normalize movement if magnitude > 1 (diagonal movement)
        if movement.magnitude() > 1.0 {
            movement = movement.normalized();
        }

        self.state.movement = movement;
        self.state.jump = jump;
        self.state.jump_pressed = jump && !self.prev_state.jump;
    }

    /// Update mouse look input
    pub fn update_mouse_look(&mut self, delta_x: f32, delta_y: f32, dt: f32) {
        let look_delta = InputVector3::new(
            delta_x * self.mouse_sensitivity,
            delta_y * self.mouse_sensitivity,
            0.0,
        );

        // Apply smoothing to look input
        self.state.look_delta.x = lerp(
            self.state.look_delta.x,
            look_delta.x,
            self.look_smoothing * dt,
        );
        self.state.look_delta.y = lerp(
            self.state.look_delta.y,
            look_delta.y,
            self.look_smoothing * dt,
        );
    }

    /// Add controller input (to be called by gamepad handling code)
    pub fn add_controller_input(
        &mut self,
        left_stick: (f32, f32),
        right_stick: (f32, f32),
        jump_button: bool,
        dt: f32,
    ) {
        // Combine keyboard and controller movement
        let controller_movement = InputVector3::new(left_stick.0, 0.0, -left_stick.1);
        
        // Apply controller sensitivity and smoothing
        let target_movement_x = self.state.movement.x + controller_movement.x * self.controller_sensitivity;
        let target_movement_z = self.state.movement.z + controller_movement.z * self.controller_sensitivity;
        
        self.state.movement.x = lerp(
            self.state.movement.x,
            target_movement_x.clamp(-1.0, 1.0),
            self.movement_smoothing * dt,
        );
        self.state.movement.z = lerp(
            self.state.movement.z,
            target_movement_z.clamp(-1.0, 1.0),
            self.movement_smoothing * dt,
        );

        // Handle right stick for looking
        let look_input = InputVector3::new(
            right_stick.0 * self.controller_sensitivity,
            right_stick.1 * self.controller_sensitivity,
            0.0,
        );

        self.state.look_delta.x += look_input.x;
        self.state.look_delta.y += look_input.y;

        // Combine jump inputs
        self.state.jump = self.state.jump || jump_button;
    }

    pub fn reset_frame(&mut self) {
        // Reset per-frame inputs
        self.state.look_delta = InputVector3::default();
        self.state.jump_pressed = false;
    }
}

/// 3D Player Controller with gimbal-based camera system
#[derive(Debug, Clone, Visit, Reflect, Default, ComponentProvider, TypeUuidProvider)]
#[type_uuid(id = "c5671d19-9f1a-4286-8486-add4ebaadaec")]
pub struct PlayerController {
    /// Camera pitch (up/down rotation)
    #[reflect(min_value = -1.57, max_value = 1.57, step = 0.1)]
    pub pitch: f32,
    /// Camera yaw (left/right rotation)  
    #[reflect(min_value = -6.28, max_value = 6.28, step = 0.1)]
    pub yaw: f32,
    
    /// Movement speed
    #[reflect(min_value = 0.0, max_value = 50.0, step = 0.1)]
    pub movement_speed: f32,
    /// Jump force
    #[reflect(min_value = 0.0, max_value = 30.0, step = 0.1)]
    pub jump_force: f32,
    /// Maximum pitch angle (prevents camera from flipping)
    #[reflect(min_value = 0.0, max_value = 1.57, step = 0.01)]
    pub max_pitch: f32,
    
    /// Camera distance from player
    #[reflect(min_value = 0.1, max_value = 20.0, step = 0.1)]
    pub camera_distance: f32,
    /// Camera height offset
    #[reflect(min_value = -5.0, max_value = 10.0, step = 0.1)]
    pub camera_height_offset: f32,
    
    /// Ground check settings
    #[reflect(min_value = 0.01, max_value = 2.0, step = 0.01)]
    pub ground_check_distance: f32,
    /// Whether the player is currently on ground
    #[visit(skip)]
    #[reflect(hidden)]
    pub is_grounded: bool,
    
    /// Handle to the camera node
    #[reflect(description = "Camera node to control for third-person view")]
    pub camera: Handle<Node>,
    /// Handle to the player body
    #[reflect(description = "Player rigidbody node to move")]
    pub player_body: Handle<Node>,
    
    /// Input manager reference
    #[visit(skip)]
    #[reflect(hidden)]
    pub input_manager: Option<InputManager>,
    
    /// Smooth yaw value for interpolation
    #[visit(skip)]
    #[reflect(hidden)]
    smooth_yaw: f32,
    
    /// Smooth pitch value for interpolation
    #[visit(skip)]
    #[reflect(hidden)]
    smooth_pitch: f32,
}

impl PlayerController {
    pub fn new(camera: Handle<Node>, player_body: Handle<Node>) -> Self {
        Self {
            pitch: 0.0,
            yaw: 0.0,
            movement_speed: 5.0,
            jump_force: 7.0,
            max_pitch: 89.0f32.to_radians(),
            camera_distance: 5.0,
            camera_height_offset: 1.5,
            ground_check_distance: 0.1,
            is_grounded: false,
            camera,
            player_body,
            input_manager: Some(InputManager::new()),
            smooth_yaw: 0.0,
            smooth_pitch: 0.0,
        }
    }

    pub fn with_input_manager(mut self, input_manager: InputManager) -> Self {
        self.input_manager = Some(input_manager);
        self
    }

    /// Update the player controller
    pub fn update(&mut self, scene: &mut Scene, dt: f32) {
        if let Some(input_manager) = &self.input_manager {
            // Extract input data to avoid borrow checker issues
            let input_state = input_manager.state.clone();
            
            self.handle_input_with_state(&input_state, scene, dt);
            self.update_camera(scene, dt);
            self.check_ground(scene);
            
            // Reset per-frame input
            if let Some(ref mut input_manager) = self.input_manager {
                input_manager.reset_frame();
            }
        }
    }

    fn handle_input_with_state(&mut self, input_state: &InputState, scene: &mut Scene, dt: f32) {
        // Handle look input (mouse/right stick)
        self.yaw -= input_state.look_delta.x * dt;
        self.pitch -= input_state.look_delta.y * dt;
        self.pitch = self.pitch.clamp(-self.max_pitch, self.max_pitch);

        // Handle movement
        if input_state.movement.magnitude() > 0.01 {
            self.apply_movement(input_state.movement.normalized(), scene, dt);
        }

        // Handle jump
        if input_state.jump_pressed && self.is_grounded {
            self.apply_jump(scene);
        }
    }

    fn apply_movement(&mut self, movement_input: InputVector3, scene: &mut Scene, dt: f32) {
        if let Some(player_body) = scene.graph.try_get_mut(self.player_body) {
            if let Some(rigid_body) = player_body.cast_mut::<RigidBody>() {
                // Calculate movement direction based on camera yaw
                let yaw_rotation = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), self.yaw);
                let movement_direction = yaw_rotation * Vector3::new(
                    movement_input.x,
                    0.0,
                    movement_input.z,
                );

                // Apply movement force
                let force = movement_direction * self.movement_speed * dt;
                let current_velocity = rigid_body.lin_vel();
                rigid_body.set_lin_vel(Vector3::new(
                    force.x,
                    current_velocity.y, // Preserve Y velocity for gravity/jumping
                    force.z,
                ));
            }
        }
    }

    fn apply_jump(&mut self, scene: &mut Scene) {
        if let Some(player_body) = scene.graph.try_get_mut(self.player_body) {
            if let Some(rigid_body) = player_body.cast_mut::<RigidBody>() {
                let mut velocity = rigid_body.lin_vel();
                velocity.y = self.jump_force;
                rigid_body.set_lin_vel(velocity);
            }
        }
    }

    fn update_camera(&mut self, scene: &mut Scene, dt: f32) {
        // Get player position first without holding the borrow
        let player_position = if let Some(player_body) = scene.graph.try_get_mut(self.player_body) {
            player_body.global_position()
        } else {
            return;
        };

        if let Some(camera_node) = scene.graph.try_get_mut(self.camera) {
            // Smooth the rotation angles
            let smoothing_factor = 8.0 * dt;
            self.smooth_yaw = lerp(self.smooth_yaw, self.yaw, smoothing_factor);
            self.smooth_pitch = lerp(self.smooth_pitch, self.pitch, smoothing_factor);

            // Calculate camera position using gimbal system
            let yaw_rotation = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), self.smooth_yaw);
            let pitch_rotation = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), self.smooth_pitch);
            
            let full_rotation = yaw_rotation * pitch_rotation;
            let camera_offset = full_rotation * Vector3::new(0.0, self.camera_height_offset, self.camera_distance);
            
            let camera_position = player_position + camera_offset;
            
            // Apply camera transform
            camera_node.local_transform_mut().set_position(camera_position);
            camera_node.local_transform_mut().set_rotation(full_rotation);
        }
    }

    fn check_ground(&mut self, scene: &mut Scene) {
        // Simple ground check - cast a ray down from player position
        if let Some(player_body) = scene.graph.try_get_mut(self.player_body) {
            let player_position = player_body.global_position();
            
            // For now, simple ground check - you can implement proper raycasting later
            self.is_grounded = player_position.y <= self.ground_check_distance;
        }
    }

    /// Process input events - call this from your main game loop
    pub fn update_keyboard_input(&mut self, forward: bool, backward: bool, left: bool, right: bool, jump: bool) {
        if let Some(ref mut input_manager) = self.input_manager {
            input_manager.update_keyboard(forward, backward, left, right, jump);
        }
    }

    /// Update mouse look - call this from your mouse input handler
    pub fn update_mouse_input(&mut self, delta_x: f32, delta_y: f32, dt: f32) {
        if let Some(ref mut input_manager) = self.input_manager {
            input_manager.update_mouse_look(delta_x, delta_y, dt);
        }
    }

    /// Add controller input
    pub fn add_controller_input(
        &mut self,
        left_stick: (f32, f32),
        right_stick: (f32, f32),
        jump_button: bool,
        dt: f32,
    ) {
        if let Some(ref mut input_manager) = self.input_manager {
            input_manager.add_controller_input(left_stick, right_stick, jump_button, dt);
        }
    }
}

// Helper function for linear interpolation
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Script implementation for PlayerController to integrate with Fyrox's script system
impl ScriptTrait for PlayerController {
    fn on_init(&mut self, _ctx: &mut ScriptContext) {
        // Initialize any script-specific logic here
        println!("Player Controller initialized!");
    }

    fn on_start(&mut self, _ctx: &mut ScriptContext) {
        // Called when the script starts
        println!("Player Controller started!");
    }

    fn on_deinit(&mut self, _ctx: &mut ScriptDeinitContext) {
        // Cleanup when script is destroyed
        println!("Player Controller destroyed!");
    }

    fn on_update(&mut self, ctx: &mut ScriptContext) {
        let dt = ctx.dt;
        self.update(&mut ctx.scene, dt);
    }
}
