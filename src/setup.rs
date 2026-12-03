use std::f32::consts::{FRAC_PI_2, FRAC_PI_8};

use bevy::{
    input::gamepad::GamepadAxis,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_enhanced_input::prelude::*;

//use bevy_asset_loader::prelude::*;

// Since it's possible to have multiple input contexts on a single entity,
// you need to define a marker component and register it in the app.
#[derive(Component, Default, Clone)]
pub struct FlyCam;

// All actions should implement the `InputAction` trait.
// It can be done manually, but we provide a derive for convenience.
// The only attribute is `action_output`, which defines the output type.
#[derive(InputAction)]
#[action_output(Vec2)]
pub struct Movement;

#[derive(InputAction)]
#[action_output(Vec2)]
pub struct Rotate;

#[derive(InputAction)]
#[action_output(f32)]
pub struct Zoom;

#[derive(InputAction)]
#[action_output(bool)]
pub struct CaptureCursor;

#[derive(InputAction)]
#[action_output(bool)]
pub struct ReleaseCursor;

pub fn setup_scene(mut commands: Commands, asset_server: Res<AssetServer>) {
    // load 3d models
    let modles = asset_server.load(GltfAssetLabel::Scene(0).from_asset("dummy/models.glb"));
    commands.spawn(WorldAssetRoot(modles));
    // add light
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(0., 1., 0.25),
    ));
}

pub fn setup_controller(mut commands: Commands, mut cursor_opt: Single<&mut CursorOptions>) {
    //commands.spawn((
    //    Camera3d::default(),
    //    Transform::from_xyz(0., 3., 10.).looking_at(Vec3::ZERO, Vec3::Y),
    //));
    //
    grab_cursor(&mut cursor_opt, true);
    commands.spawn_scene(bsn! {
        Camera3d
            ~Transform::from_xyz(0., 3., 10.).looking_at(Vec3::ZERO, Vec3::Y)
            FlyCam
            Actions<FlyCam> [
                Action::<Movement>::new()

                DeadZone
                SmoothNudge
                DeltaScale
                ~Scale::splat(10.0)

                Bindings [
                    {preset::cardinal::wasd_keys()}
                    --
                    {preset::axial::left_stick()}
                ]
                --
                Action::<Rotate>::new()
                DeltaScale
                Bindings [
                    Binding::mouse_motion()
                    ~Negate::all()
                    --
                    {preset::axial::new(
                        (GamepadAxis::RightStickX, Scale::splat(500.0), Negate::x()),
                        (GamepadAxis::RightStickY, Scale::splat(500.0), Negate::x()),
                    )}
                ]
                --
                Action::<CaptureCursor>::new()
                Bindings [
                    Binding(MouseButton::Left)
                ]
                --
                Action::<ReleaseCursor>::new()
                Bindings [
                    Binding(KeyCode::Escape)
                ]
            ]

    });
}

pub fn apply_movement(movement: On<Fire<Movement>>, mut transforms: Query<&mut Transform>) {
    let mut transform = transforms.get_mut(movement.context).unwrap();

    // move camera direction
    let rotation = transform.rotation;

    let mut velocity = movement.value.extend(0.0).xyz();
    velocity.z = -velocity.z;

    transform.translation += rotation * velocity
}

pub fn rotate(
    rotate: On<Fire<Rotate>>,
    mut transforms: Query<&mut Transform>,
    cursor_opt: Single<&mut CursorOptions>,
) {
    if cursor_opt.visible {
        return;
    }

    let mut transform = transforms.get_mut(rotate.context).unwrap();
    let (mut yaw, mut pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);

    yaw += rotate.value.x.to_radians();
    pitch += rotate.value.y.to_radians();

    pitch = pitch.clamp(-89.9f32.to_radians(), 89.9f32.to_radians());

    transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.);
}

pub fn zoom(zoom: On<Fire<Zoom>>, mut projections: Query<&mut Projection>) {
    let mut projection = projections.get_mut(zoom.context).unwrap();
    let Projection::Perspective(projection) = &mut *projection else {
        panic!("camera should be perspective");
    };
    projection.fov = (projection.fov + zoom.value).clamp(FRAC_PI_8, FRAC_PI_2);
}

pub fn capture_cursor(
    _on: On<Complete<CaptureCursor>>,
    mut cursor_opt: Single<&mut CursorOptions>,
) {
    grab_cursor(&mut cursor_opt, true);
}

pub fn release_cursor(
    _on: On<Complete<CaptureCursor>>,
    mut cursor_opt: Single<&mut CursorOptions>,
) {
    grab_cursor(&mut cursor_opt, false);
}

fn grab_cursor(cursor_opt: &mut CursorOptions, grab: bool) {
    cursor_opt.grab_mode = if grab {
        CursorGrabMode::Confined
    } else {
        CursorGrabMode::None
    };
    cursor_opt.visible = !grab;
}
