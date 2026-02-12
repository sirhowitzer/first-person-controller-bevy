use std::f32::consts::FRAC_PI_2;

use bevy::{prelude::*, scene::SceneInstanceReady, color::palettes::css, input::mouse::AccumulatedMouseMotion};
use bevy::window::{CursorGrabMode, CursorOptions};

use avian3d::prelude::*;

use bevy_tnua::prelude::*;
use bevy_tnua_avian3d::prelude::*;

use bevy_tnua::builtins::{
    TnuaBuiltinJump, TnuaBuiltinJumpConfig, TnuaBuiltinWalk, TnuaBuiltinWalkConfig,
};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            TnuaControllerPlugin::<ControlScheme>::new(FixedUpdate),
            TnuaAvian3dPlugin::new(FixedUpdate),
        ))
        .add_observer(
            |ready: On<SceneInstanceReady>,
             children: Query<&Children>,
             characters: Query<&Character>| {
                for entity in
                    children.iter_descendants(ready.entity)
                {
                    let Ok(character) =
                        characters.get(entity)
                    else {
                        continue;
                    };
                    info!(?character);
                }
            },
        )
        .add_systems(
            Startup,
            (setup_settings, setup_level, setup_player),
        )
        .add_systems(Update, update_player_controls.in_set(TnuaUserControlsSystems))
        .run();
}

#[derive(Component, Default, Reflect, Debug)]
#[reflect(Component, Default)]
#[type_path = "api"]
struct Character {
    name: String,
}

#[derive(TnuaScheme)]
#[scheme(basis = TnuaBuiltinWalk)]
enum ControlScheme {
    Jump(TnuaBuiltinJump),
}

#[derive(Debug, Component)]
struct PlayerCamera;


#[derive(Debug, Component, Deref, DerefMut)]
struct CameraSensitivity(Vec2);

impl Default for CameraSensitivity {
    fn default() -> Self {
        Self(
            Vec2::new(0.003, 0.002),
        )
    }
}

fn setup_settings(
  mut cursor_options: Single<&mut CursorOptions, With<Window>>,
) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked
}

fn setup_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    //POINT LIGHT
    commands.spawn((PointLight::default(), Transform::from_xyz(5.0, 5.0, 15.0)));

    //DIRECTIONAL LIGHT
    commands.spawn((
        DirectionalLight {
            illuminance: 4000.0,
            shadows_enabled: true,
            ..Default::default()
        },
        Transform::default().looking_at(-Vec3::Y, Vec3::Z),
    ));

    //CIRCLE GROUND
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(50.0))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        RigidBody::Static,
        ColliderConstructor::TrimeshFromMesh,
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));

    //GREEN SQUARE PLATFORM
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(10.0, 1.0, 10.0))),
        MeshMaterial3d(materials.add(Color::from(css::GREEN))),
        RigidBody::Static,
        Collider::cuboid(10.0, 1.0, 10.0),
        Transform::from_xyz(-5.0, 5.0, -15.0),
    ));

    //PURPLE SQUARE PLATFORM
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(10.0, 1.0, 10.0))),
        MeshMaterial3d(materials.add(Color::from(css::PURPLE))),
        RigidBody::Static,
        Collider::cuboid(10.0, 1.0, 10.0),
        Transform::from_xyz(15.0, 10.0, -18.0),
    ));

    //YELLOW SQUARE PLATFORM
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(10.0, 1.0, 10.0))),
        MeshMaterial3d(materials.add(Color::from(css::YELLOW))),
        RigidBody::Static,
        Collider::cuboid(10.0, 1.0, 10.0),
        Transform::from_xyz(0.0, 15.0, -24.0),
    ));
}

fn setup_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,   
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut control_scheme_configs: ResMut<Assets<ControlSchemeConfig>>,
) {

    commands.spawn((
        Mesh3d(meshes.add(Capsule3d {
            radius: 0.5,
            half_length: 1.5,
        })),
        MeshMaterial3d(materials.add(Color::from(css::DARK_CYAN))),
        Transform::from_xyz(0.0, 5.0, 0.0),
        RigidBody::Dynamic,
        Collider::capsule(0.5, 1.5),

        TnuaController::<ControlScheme>::default(),
        TnuaConfig::<ControlScheme>(control_scheme_configs.add(ControlSchemeConfig {
            basis: TnuaBuiltinWalkConfig {
                float_height: 2.5,
                ..Default::default()
            },
            jump: TnuaBuiltinJumpConfig {
                height: 4.0,
                ..Default::default()
            },
        })),
        TnuaAvian3dSensorShape(Collider::cylinder(0.49, 0.0)),
        LockedAxes::ROTATION_LOCKED,
    )).with_children(|parent| {
        parent.spawn((
            PlayerCamera,
            CameraSensitivity::default(),
            Transform::from_xyz(0.0, 1.25, 0.0),
            Visibility::default(),
            children![
                (
                    Camera3d::default(),
                    Projection::from(PerspectiveProjection {
                        fov: 90.0_f32.to_radians(),
                        ..default()
                    }),
                )
            ],
        ));
    });
}


fn update_player_controls(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<&mut TnuaController<ControlScheme>>,
    accumulated_mouse_motion: Res<AccumulatedMouseMotion>,
    camera_query: Single<(&mut Transform, &CameraSensitivity), With<PlayerCamera>>,
) {
    //CAMERA MOVEMENT
    let (mut camera_transform, camera_sensitivity) = camera_query.into_inner();

    let delta = accumulated_mouse_motion.delta;

    if delta != Vec2::ZERO {

        let delta_yaw = -delta.x * camera_sensitivity.x;
        let delta_pitch = -delta.y * camera_sensitivity.y;

        let (yaw, pitch, roll) = camera_transform.rotation.to_euler(EulerRot::YXZ);
        let yaw = yaw + delta_yaw;


        const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
        let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);

        camera_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }
    
    //PLAYER MOVEMENT
    let Ok(mut controller) = player_query.single_mut() else {
        return;
    };
    controller.initiate_action_feeding();

    let mut direction = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        direction += Vec3::new(camera_transform.forward().x, 0.0, camera_transform.forward().z);
    }
    if keyboard.pressed(KeyCode::KeyS) {
        direction += Vec3::new(camera_transform.back().x, 0.0, camera_transform.back().z);
    }
    if keyboard.pressed(KeyCode::KeyA) {
        direction += Vec3::new(camera_transform.left().x, 0.0, camera_transform.left().z);
    }
    if keyboard.pressed(KeyCode::KeyD) {
        direction += Vec3::new(camera_transform.right().x, 0.0, camera_transform.right().z);
    }

    controller.basis = TnuaBuiltinWalk {
        desired_motion: direction.normalize_or_zero(),

        ..Default::default()
    };


    //JUMP
    if keyboard.pressed(KeyCode::Space) {
        controller.action(ControlScheme::Jump(Default::default()));
    }
}
