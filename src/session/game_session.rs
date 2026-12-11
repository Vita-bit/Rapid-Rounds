use bevy::input::common_conditions::*;
use bevy::prelude::*;
use bevy::window::*;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy_hanabi::prelude::*;

use crate::session::states::AppState;
use crate::homescreen::plugin::HomescreenPlugin;
use crate::lobby::plugin::LobbyPlugin;
use crate::settings::plugin::SettingsPlugin;
use crate::client::plugin::ClientPlugin;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins(DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(create_game_window()),
                    ..default()
                }))
            .add_plugins(
                (
                    HanabiPlugin,
                    FrameTimeDiagnosticsPlugin::default()
                ))
            .init_state::<AppState>()
            .add_plugins(
                (
                    HomescreenPlugin,
                    LobbyPlugin,
                    SettingsPlugin,
                    ClientPlugin
                ))
            .add_systems(Update, change_window_mode.run_if(input_just_pressed(KeyCode::F11)));
    }
}

fn create_game_window() -> Window {
    Window {
        title: "Rapid Rounds".to_string(),
        mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        resizable: true,
        name: Some("Rapid Rounds".to_string()),
        present_mode: PresentMode::Mailbox, //TODO: make this a setting
        ..default()
    }
}

fn change_window_mode(mut window: Single<&mut Window, With<PrimaryWindow>>) {
    window.mode = match window.mode {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary) => WindowMode::Windowed,
        _ => WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
    };
}
