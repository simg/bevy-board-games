use bevy::prelude::*;
use crate::AppState;

/// UI plugin for common interface elements
pub struct UIPlugin;

impl Plugin for UIPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_cameras)
            .add_systems(OnEnter(AppState::MainMenu), setup_main_menu)
            .add_systems(Update, (
                handle_main_menu_buttons,
                handle_game_selection_buttons,
                handle_in_game_ui,
            ))
            .add_systems(OnExit(AppState::MainMenu), cleanup_main_menu)
            .add_systems(OnEnter(AppState::GameSelection), setup_game_selection)
            .add_systems(OnExit(AppState::GameSelection), cleanup_game_selection)
            .add_systems(OnEnter(AppState::InGame), (setup_game_ui, disable_ui_camera))
            .add_systems(OnExit(AppState::InGame), (cleanup_game_ui, enable_ui_camera));
    }
}

#[derive(Component)]
struct MainMenuUI;

#[derive(Component)]
struct GameSelectionUI;

#[derive(Component)]
struct GameUI;

#[derive(Component)]
struct PlayButton;

#[derive(Component)]
struct SettingsButton;

#[derive(Component)]
struct BackButton;

#[derive(Component)]
struct UiCamera;

#[derive(Component)]
struct DraughtsButton;

#[derive(Component)]
struct ChessButton;

fn setup_cameras(mut commands: Commands) {
    // Spawn a 2D camera for UI that persists across all states
    commands.spawn((Camera2dBundle::default(), UiCamera));
}

fn setup_main_menu(mut commands: Commands) {
    // Main menu UI
    commands.spawn((
        NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            background_color: Color::srgb(0.1, 0.1, 0.1).into(),
            ..default()
        },
        MainMenuUI,
    ))
    .with_children(|parent| {
        // Title
        parent.spawn(TextBundle::from_section(
            "Board Games",
            TextStyle {
                font_size: 60.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        // Buttons container
        parent.spawn(NodeBundle {
            style: Style {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                margin: UiRect::top(Val::Px(50.0)),
                ..default()
            },
            ..default()
        }).with_children(|parent| {
            // Play button
            parent.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(50.0),
                        margin: UiRect::all(Val::Px(10.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: Color::srgb(0.2, 0.6, 0.2).into(),
                    ..default()
                },
                PlayButton,
            )).with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    "Play",
                    TextStyle {
                        font_size: 24.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ));
            });
            
            // Settings button
            // parent.spawn((
            //     ButtonBundle {
            //         style: Style {
            //             width: Val::Px(200.0),
            //             height: Val::Px(50.0),
            //             margin: UiRect::all(Val::Px(10.0)),
            //             justify_content: JustifyContent::Center,
            //             align_items: AlignItems::Center,
            //             ..default()
            //         },
            //         background_color: Color::srgb(0.4, 0.4, 0.4).into(),
            //         ..default()
            //     },
            //     SettingsButton,
            // )).with_children(|parent| {
            //     parent.spawn(TextBundle::from_section(
            //         "Settings",
            //         TextStyle {
            //             font_size: 24.0,
            //             color: Color::WHITE,
            //             ..default()
            //         },
            //     ));
            // });
        });
    });
}

fn handle_main_menu_buttons(
    mut interaction_query: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<Button>)>,
    play_button_query: Query<&Interaction, (Changed<Interaction>, With<PlayButton>)>,
    settings_button_query: Query<&Interaction, (Changed<Interaction>, With<SettingsButton>)>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    // Handle button color changes
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = Color::srgb(0.35, 0.75, 0.35).into();
            }
            Interaction::Hovered => {
                *color = Color::srgb(0.25, 0.75, 0.25).into();
            }
            Interaction::None => {
                *color = Color::srgb(0.2, 0.6, 0.2).into();
            }
        }
    }
    
    // Handle play button
    for interaction in &play_button_query {
        if *interaction == Interaction::Pressed {
            next_state.set(AppState::GameSelection);
        }
    }
    
    // Handle settings button
    for interaction in &settings_button_query {
        if *interaction == Interaction::Pressed {
            next_state.set(AppState::Settings);
        }
    }
}

fn setup_game_selection(mut commands: Commands) {
    commands.spawn((
        NodeBundle {
            style: Style {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            background_color: Color::srgb(0.1, 0.1, 0.1).into(),
            ..default()
        },
        GameSelectionUI,
    )).with_children(|parent| {
        parent.spawn(TextBundle::from_section(
            "Select a Game",
            TextStyle {
                font_size: 40.0,
                color: Color::WHITE,
                ..default()
            },
        ));
        
        parent.spawn(NodeBundle {
            style: Style {
                flex_direction: FlexDirection::Column,
                margin: UiRect::top(Val::Px(30.0)),
                ..default()
            },
            ..default()
        }).with_children(|parent| {
            // Draughts button
            parent.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(50.0),
                        margin: UiRect::all(Val::Px(10.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: Color::srgb(0.6, 0.2, 0.2).into(),
                    ..default()
                },
                DraughtsButton,
            )).with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    "Draughts",
                    TextStyle {
                        font_size: 24.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ));
            });
            
            // Chess button
            parent.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(50.0),
                        margin: UiRect::all(Val::Px(10.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: Color::srgb(0.2, 0.4, 0.6).into(),
                    ..default()
                },
                ChessButton,
            )).with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    "Chess",
                    TextStyle {
                        font_size: 24.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ));
            });
            
            // Back button
            parent.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(50.0),
                        margin: UiRect::all(Val::Px(10.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    background_color: Color::srgb(0.4, 0.4, 0.4).into(),
                    ..default()
                },
                BackButton,
            )).with_children(|parent| {
                parent.spawn(TextBundle::from_section(
                    "Back",
                    TextStyle {
                        font_size: 24.0,
                        color: Color::WHITE,
                        ..default()
                    },
                ));
            });
        });
    });
}

fn handle_game_selection_buttons(
    draughts_button_query: Query<&Interaction, (Changed<Interaction>, With<DraughtsButton>)>,
    chess_button_query: Query<&Interaction, (Changed<Interaction>, With<ChessButton>)>,
    back_button_query: Query<&Interaction, (Changed<Interaction>, With<BackButton>)>,
    mut next_state: ResMut<NextState<AppState>>,
    mut current_game: ResMut<crate::CurrentGame>,
) {
    for interaction in &draughts_button_query {
        if *interaction == Interaction::Pressed {
            info!("Draughts button pressed! Changing to InGame state...");
            current_game.name = Some("draughts".to_string());
            next_state.set(AppState::InGame);
        }
    }
    
    for interaction in &chess_button_query {
        if *interaction == Interaction::Pressed {
            info!("Chess button pressed! Changing to InGame state...");
            current_game.name = Some("chess".to_string());
            next_state.set(AppState::InGame);
        }
    }
    
    for interaction in &back_button_query {
        if *interaction == Interaction::Pressed {
            next_state.set(AppState::MainMenu);
        }
    }
}fn setup_game_ui(_commands: Commands) {
    // Don't spawn any UI overlay - let the 3D game render directly
    info!("Game UI setup - no overlay, 3D game will render");
}

fn handle_in_game_ui(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::MainMenu);
    }
}

fn cleanup_main_menu(mut commands: Commands, query: Query<Entity, With<MainMenuUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn cleanup_game_selection(mut commands: Commands, query: Query<Entity, With<GameSelectionUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn cleanup_game_ui(mut commands: Commands, query: Query<Entity, With<GameUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn disable_ui_camera(mut camera_query: Query<&mut Camera, With<UiCamera>>) {
    if let Ok(mut camera) = camera_query.get_single_mut() {
        info!("Disabling 2D UI camera");
        camera.is_active = false;
    } else {
        warn!("Could not find UI camera to disable!");
    }
}

fn enable_ui_camera(mut camera_query: Query<&mut Camera, With<UiCamera>>) {
    if let Ok(mut camera) = camera_query.get_single_mut() {
        info!("Enabling 2D UI camera");
        camera.is_active = true;
    } else {
        warn!("Could not find UI camera to enable!");
    }
}