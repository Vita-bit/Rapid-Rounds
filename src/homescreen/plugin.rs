use std::time::Duration;

use bevy::prelude::*;
use bevy::picking::hover::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{Button, Activate, observe};
use bevy::diagnostic::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy_hanabi::prelude::*;

use renet::DefaultChannel;

use crate::session::states::*;
use crate::homescreen::substates::choosing_game::sub_plugin::ChoosingGamePlugin;
use crate::homescreen::substates::menu::sub_plugin::MenuPlugin;
use crate::client::plugin::SendToServer;

pub struct HomescreenPlugin;

#[derive(Resource)]
struct CameraSendTimer(Timer);

#[derive(Component, Default)]
pub struct RRHomescreenCamera {
    velocity: Vec3,
}

#[derive(Component)]
struct RRStartgameButton;

#[derive(Component)]
struct RRSettingsButton;

#[derive(Component)]
struct RRCameraPosInfo;

#[derive(Component)]
struct RRPortalEffect;

#[derive(Component)]
struct RRFpsCounter;

#[derive(SubStates, Clone, Eq, PartialEq, Hash, Debug, Default)]
#[source(AppState = AppState::Homescreen)]
pub enum HomescreenSubstates {
    #[default]
    Menu,
    ChoosingGame,
    Loading,
}

impl Plugin for HomescreenPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_sub_state::<HomescreenSubstates>()
            .insert_resource(CameraSendTimer(Timer::new(Duration::from_secs(1u64), TimerMode::Repeating)))
            .add_plugins(
                (
                    ChoosingGamePlugin,
                    MenuPlugin
                ))
            .add_systems
                (
                    OnEnter(AppState::Homescreen),
                    (
                        setup_homescreen,
                        setup_homescreen_buttons,
                        test_3d,
                        spawn_portal_effect
                    ).chain()
                )
            .add_systems
                (
                    Update,
                    (
                        homescreen_input,
                        update_startgame_button_appearance,
                        update_settings_button_appearance,
                        move_camera_input,
                        update_camera_info,
                        send_camera_to_server,
                        animate_portal_effect,
                        update_fps_counter,
                        rotate_camera_mouse
                    )
                    .run_if(in_state(AppState::Homescreen))
                );
    }
}

fn setup_homescreen(mut commands: Commands) {
    commands.insert_resource(ClearColor(Color::hsl(0f32, 0f32, 1f32)));

    commands.spawn((
        Camera3d::default(),
        RRHomescreenCamera::default(),
        Transform::from_xyz(15f32, 5f32, 10f32).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(AppState::Homescreen),
    ));
}

fn homescreen_input(keys: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if keys.just_pressed(KeyCode::Digit1) {
        next.set(AppState::Lobby);
    }
}

fn move_camera_input
(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    camera: Single<(&mut Transform, &mut RRHomescreenCamera)>
)
{
    let (mut transform, mut cam) = camera.into_inner();

    let speed: f32 = 0.5f32;
    let smoothing: f32 = 6f32;
    let forward: Vec3 = transform.forward().with_y(0f32).normalize_or_zero();
    let right: Vec3 = transform.right().with_y(0f32).normalize_or_zero();

    let mut dir: Vec3 = Vec3::ZERO;

    if keys.pressed(KeyCode::KeyW) {
        dir += forward;
    }
    if keys.pressed(KeyCode::KeyS) {
        dir -= forward;
    }
    if keys.pressed(KeyCode::KeyD) {
        dir += right;
    }
    if keys.pressed(KeyCode::KeyA) {
        dir -= right;
    }
    if keys.pressed(KeyCode::Space) {
        dir += Vec3::Y;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        dir -= Vec3::Y;
    }

    let target_velocity: Vec3 = dir.normalize_or_zero() * speed;
    let delta_time: f32 = time.delta_secs();

    cam.velocity.smooth_nudge(&target_velocity, smoothing, delta_time);
    transform.translation += cam.velocity;
}

fn startgame_button() -> impl Bundle {
    (
        Button,
        RRStartgameButton,
        Hovered::default(),
        Node {
            width: percent(100),
            height: px(65),
            border: UiRect::all(px(5)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            margin: UiRect { left: Val::Px(50f32), right: Val::Px(50f32), top: Val::Px(20f32), bottom: Val::Px(0f32) },
            ..default()
        },
        BorderColor::all(Color::BLACK),
        BackgroundColor(Color::WHITE),
        children![(
            Text::new("Start Game"),
            TextFont {
                font_size: FontSize::Px(33.0),
                ..default()
            },
            TextColor(Color::BLACK),
        )],
    )
}

fn settings_button() -> impl Bundle {
    (
        Button,
        RRSettingsButton,
        Hovered::default(),
        Node {
            width: percent(100),
            height: px(65),
            border: UiRect::all(px(5)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            margin: UiRect { left: Val::Px(50f32), right: Val::Px(50f32), top: Val::Px(20f32), bottom: Val::Px(0f32) },
            ..default()
        },
        BorderColor::all(Color::BLACK),
        BackgroundColor(Color::WHITE),
        children![(
            Text::new("Settings"),
            TextFont {
                font_size: FontSize::Px(33.0),
                ..default()
            },
            TextColor(Color::BLACK),
        )],
    )
}

fn camera_info_text() -> impl Bundle {
    (
        Text::new("No camera found"),
        RRCameraPosInfo,
        TextFont {
            font_size: FontSize::Px(15f32),
            ..default()
        },
        TextColor(Color::BLACK),
        Node {
            position_type: PositionType::Absolute,
            bottom : px(5),
            left : px(5),
            ..default()
        }
    )
}

fn setup_homescreen_buttons(mut commands: Commands) {
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            align_content: AlignContent::Start,
            justify_content: JustifyContent::Start,
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
        children![
            (
                startgame_button(),
                observe(|_activate: On<Activate>, mut next: ResMut<NextState<AppState>>| {
                    next.set(AppState::Lobby);
                }),
            ),
            (
                settings_button(),
                observe(|_activate: On<Activate>, mut next: ResMut<NextState<AppState>>| {
                    next.set(AppState::Settings);
                }),
            ),
            (
                camera_info_text()
            ),
            (
                fps_counter()
            )
        ],
        DespawnOnExit(AppState::Homescreen),
    ));
}

fn fps_counter() -> impl Bundle {
    (
        Text::new("FPS loading..."),
        RRFpsCounter,
        TextFont {
            font_size: FontSize::Px(15f32),
            ..default()
        },
        TextColor(Color::BLACK),
        Node {
            position_type: PositionType::Absolute,
            bottom : px(5),
            right : px(5),
            ..default()
        }
    )
}

fn update_startgame_button_appearance(
    mut buttons: Query
        <
        (
            &Hovered,
            Has<Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children
        ),
        (
            With<Button>,
            With<RRStartgameButton>,
        )
        >,
    mut text_query: Query<(&mut Text, &mut TextColor)>
)
{
    for (hovered, pressed, mut bg_color, mut border_color, children) in &mut buttons {
        let Ok((mut text, mut color)) = text_query.get_mut(children[0]) else {
            continue;
        };
        match (hovered.get(), pressed) {
            (_, true) => {
                **text = "Loading...".to_string();
                **color = Color::WHITE;
                *bg_color = BackgroundColor(Color::BLACK);
                border_color.set_all(Color::WHITE);
            },
            (true, false) => {
                **color = Color::WHITE;
                *bg_color = BackgroundColor(Color::hsl(0f32, 0f32, 0.55f32));
                border_color.set_all(Color::BLACK);
            },
            (false, false) => {
                **text = "Start Game".to_string();
                **color = Color::BLACK;
                *bg_color = BackgroundColor(Color::WHITE);
                border_color.set_all(Color::BLACK);
            }
        }
    }
}

fn update_settings_button_appearance(
    mut buttons: Query
        <
        (
            &Hovered,
            Has<Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children
        ),
        (
            With<Button>,
            With<RRSettingsButton>
        ),
        >,
    mut text_query: Query<(&mut Text, &mut TextColor)>
)
{
    for (hovered, pressed, mut bg_color, mut border_color, children) in &mut buttons {
        let Ok((mut text, mut color)) = text_query.get_mut(children[0]) else {
            continue;
        };
        match (hovered.get(), pressed) {
            (_, true) => {
                **text = "Loading...".to_string();
                **color = Color::WHITE;
                *bg_color = BackgroundColor(Color::BLACK);
                border_color.set_all(Color::WHITE);
            },
            (true, false) => {
                **color = Color::WHITE;
                *bg_color = BackgroundColor(Color::hsl(0f32, 0f32, 0.55f32));
                border_color.set_all(Color::BLACK);
            },
            (false, false) => {
                **text = "Settings".to_string();
                **color = Color::BLACK;
                *bg_color = BackgroundColor(Color::WHITE);
                border_color.set_all(Color::BLACK);
            }
        }
    }
}

fn update_camera_info
(
    mut info: Single<&mut Text, With<RRCameraPosInfo>>,
    camera: Single<&Transform, With<RRHomescreenCamera>>
)
{
    let pos: Vec3 = camera.translation;
    info.0 = format!("Camera position: X {:.2} Y {:.2} Z {:.2}", pos.x, pos.y, pos.z);
}

fn test_3d
(
    mut commands: Commands,
    assets: Res<AssetServer>,
)
{
    commands.spawn((
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("test.glb"))),
        Transform::from_xyz(0f32, 0f32, 0f32),
        DespawnOnExit(AppState::Homescreen),
    ));

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4f32, 8f32, 4f32).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(AppState::Homescreen),
    ));
}

fn send_camera_to_server(mut to_server: MessageWriter<SendToServer>, cam_pos: Single<&Transform, With<RRHomescreenCamera>>, time: Res<Time>, mut timer: ResMut<CameraSendTimer>) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    let pos: Vec3 = cam_pos.translation;
    let text: String = format!("[CAMINFO] {:.2} {:.2} {:.2}", pos.x, pos.y, pos.z);
    to_server.write(SendToServer::new(DefaultChannel::ReliableOrdered, text));
}

fn create_portal_effect() -> EffectAsset {
    let mut color_gradient = bevy_hanabi::Gradient::new();
    color_gradient.add_key(0.0, Vec4::new(0.2, 0.9, 1.0, 1.0));
    color_gradient.add_key(0.3, Vec4::new(0.1, 0.3, 1.0, 1.0));
    color_gradient.add_key(0.8, Vec4::new(0.6, 0.0, 0.9, 1.0));
    color_gradient.add_key(1.0, Vec4::new(0.6, 0.0, 0.9, 0.0));

    let mut size_gradient = bevy_hanabi::Gradient::new();
    size_gradient.add_key(0.3, Vec3::new(0.15, 0.02, 1.0));
    size_gradient.add_key(1.0, Vec3::splat(0f32));

    let writer = ExprWriter::new();

    let init_pos = SetPositionCircleModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        axis: writer.lit(Vec3::Y).expr(),
        radius: writer.lit(2f32).expr(),
        dimension: ShapeDimension::Surface,
    };
    let init_age = SetAttributeModifier::new(
        Attribute::AGE,
        writer.lit(0f32).expr(),
    );
    let init_lifetime = SetAttributeModifier::new(
        Attribute::LIFETIME,
        writer.lit(0.6f32).uniform(writer.lit(1.3f32)).expr(),
    );
    let update_drag = LinearDragModifier::new(writer.lit(2f32).expr());

    let mut module = writer.finish();
    let tangent_accel = TangentAccelModifier::constant(&mut module, Vec3::ZERO, Vec3::Y, 30f32);

    EffectAsset::new(16384, SpawnerSettings::rate(3000f32.into()), module)
        .with_name("homescreen_portal")
        .init(init_pos)
        .init(init_age)
        .init(init_lifetime)
        .update(update_drag)
        .update(tangent_accel)
        .render(ColorOverLifetimeModifier::new(color_gradient))
        .render(SizeOverLifetimeModifier {
            gradient: size_gradient,
            screen_space_size: false,
        })
        .render(OrientModifier::new(OrientMode::AlongVelocity))
}

fn spawn_portal_effect(mut commands: Commands, mut effects: ResMut<Assets<EffectAsset>>) {
    let handle: Handle<EffectAsset> = effects.add(create_portal_effect());

    commands.spawn((
        Name::new("homescreen_portal"),
        ParticleEffect::new(handle),
        RRPortalEffect,
        Transform::from_xyz(0f32, 4f32, 0f32),
        DespawnOnExit(AppState::Homescreen),
    ));
}

fn animate_portal_effect(time: Res<Time>, mut portal: Single<&mut Transform, With<RRPortalEffect>>) {
    let t: f32 = time.elapsed_secs();
    portal.rotation = Quat::from_rotation_x((t * 0.7f32).sin() * 0.4f32)
        * Quat::from_rotation_z((t * 0.5f32).cos() * 0.4f32);
}

fn update_fps_counter
(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Single<&mut Text, With<RRFpsCounter>>
)
{
    if let Some(value) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS).and_then(|fps| fps.smoothed()) {
        query.0 = format!("{value:>4.0} FPS");
    }
    else {
        query.0 = String::from("FPS loading...");
    }
}

fn rotate_camera_mouse
(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut transform: Single<&mut Transform, With<RRHomescreenCamera>>
)
{
    if !mouse_buttons.pressed(MouseButton::Right) {
        return;
    }

    let delta: Vec2 = mouse_motion.delta;
    if delta == Vec2::ZERO {
        return;
    }

    let sensitivity: f32 = 0.003f32;
    let pitch_limit: f32 = std::f32::consts::FRAC_PI_2 - 0.01f32;

    let (mut yaw, mut pitch, _roll) = transform.rotation.to_euler(EulerRot::YXZ);

    yaw -= delta.x * sensitivity;
    pitch -= delta.y * sensitivity;
    pitch = pitch.clamp(-pitch_limit, pitch_limit);

    transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0f32);
}
