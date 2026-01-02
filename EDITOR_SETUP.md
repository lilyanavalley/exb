# Using PlayerController in Fyrox Editor

The PlayerController component should now be visible and editable in the Fyrox Editor. Here's how to set it up:

## Setting Up PlayerController in Editor

### 1. Create Your Scene Structure
First, create the basic scene structure:
- **Player Body**: A RigidBody node with a collider (this will be the physical representation of the player)
- **Camera**: A Camera node (this will follow the player for third-person view)

### 2. Adding the PlayerController Script
1. Select the node where you want to add the PlayerController (usually the player body or a parent node)
2. In the Inspector, click "Add Script" 
3. Select "Player Controller" from the list
4. The PlayerController script will be added to the node

### 3. Configuring the PlayerController
Once added, you'll see these editable properties in the Inspector:

#### **Movement Properties**
- **Movement Speed** (0.0-50.0): How fast the player moves
- **Jump Force** (0.0-30.0): How strong the jump is
- **Ground Check Distance** (0.01-2.0): Distance to check for ground below player

#### **Camera Properties**  
- **Camera Distance** (0.1-20.0): How far the camera follows behind
- **Camera Height Offset** (-5.0-10.0): Height offset of camera above player
- **Max Pitch** (0.0-1.57): Maximum up/down look angle (in radians)

#### **Current Rotation**
- **Pitch** (-1.57-1.57): Current up/down rotation (read-only during play)
- **Yaw** (-6.28-6.28): Current left/right rotation (read-only during play)

#### **Node Assignments**
- **Camera**: Drag your camera node here from the scene tree
- **Player Body**: Drag your player rigid body node here from the scene tree

### 4. Node Assignment
The most important step is assigning the nodes:

1. **Camera Node**: 
   - Drag the Camera node from your scene tree into the "Camera" field
   - This camera will automatically follow and rotate around the player

2. **Player Body**: 
   - Drag the RigidBody node that represents your player into the "Player Body" field  
   - This is the node that will actually move when inputs are received

### 5. Input Handling
The PlayerController handles input automatically, but you need to feed it input events. You can do this in your main game plugin by:

```rust
// In your game's update loop
if let Some(player_controller) = scene.graph.try_get_script_mut::<PlayerController>(player_node) {
    // Example: Handle keyboard input
    let forward = input.is_key_pressed(VirtualKeyCode::W);
    let backward = input.is_key_pressed(VirtualKeyCode::S);
    let left = input.is_key_pressed(VirtualKeyCode::A);
    let right = input.is_key_pressed(VirtualKeyCode::D);
    let jump = input.is_key_pressed(VirtualKeyCode::Space);
    
    player_controller.update_keyboard_input(forward, backward, left, right, jump);
    
    // Handle mouse look
    let (mouse_x, mouse_y) = input.mouse_delta();
    player_controller.update_mouse_input(mouse_x, mouse_y, dt);
}
```

## Common Setup Tips

### Recommended Scene Structure
```
Player (Empty Node)
├── PlayerBody (RigidBody + Collider)
│   └── PlayerModel (Model/Mesh)
└── CameraTarget (Empty Node)
    └── Camera (Camera)
```

### Typical Configuration Values
- **Movement Speed**: 5.0-8.0 for walking speed
- **Jump Force**: 7.0-12.0 for realistic jumping
- **Camera Distance**: 3.0-6.0 for third-person view
- **Camera Height Offset**: 1.0-2.0 for over-shoulder view
- **Max Pitch**: 1.3-1.5 radians (about 75-85 degrees)

### Physics Setup
Make sure your player body has:
- **RigidBody**: Set to Dynamic mode
- **Collider**: Capsule or Box shape
- **Mass**: Around 1.0-10.0
- **Linear Damping**: 0.1-0.5 to prevent sliding
- **Angular Damping**: High value (0.8-1.0) to prevent spinning

## Troubleshooting

### "Property editor not found" error
- Make sure you've built the project after adding the PlayerController
- Restart the editor if the script doesn't appear immediately
- Check that the PlayerController is properly registered in your game plugin

### Camera not moving
- Verify the Camera node is assigned in the PlayerController properties
- Make sure the Camera node is not constrained by other scripts or animations
- Check that the Camera Distance is not 0

### Player not moving  
- Verify the Player Body node is assigned and has a RigidBody component
- Ensure the RigidBody is set to Dynamic mode
- Check that gravity and physics are enabled in the scene
- Make sure input is being processed (add debug prints to verify)

### Handle assignment not working
- Node handles should be assigned by dragging from the scene tree in the editor
- Make sure both the Camera and Player Body nodes exist in the scene
- Save and reload the scene if handles appear to be lost

The PlayerController should now work seamlessly in the Fyrox Editor with full property editor support!
