use bevy::prelude::*;
use board_games_core::{BoardGame, GameEnded, Player};
use crate::plugin::{DraughtsGameResource, DraughtsPieceEntity};
use crate::move_history::MoveHistory;

/// Resource to track if game has ended (allows reset)
#[derive(Resource, Default)]
pub struct GameEndedState {
    pub ended: bool,
}

/// System to check for game end conditions
pub(crate) fn check_win_condition_system(
    game_res: Res<DraughtsGameResource>,
    mut game_ended_events: EventWriter<GameEnded>,
    mut game_ended_state: ResMut<GameEndedState>,
) {
    // Only check if game hasn't ended yet
    if game_ended_state.ended {
        return;
    }

    if game_res.game.is_game_over(&game_res.state) {
        let winner = game_res.game.get_winner(&game_res.state);
        
        info!("Game Over! Winner: {:?}", winner);
        
        game_ended_events.send(GameEnded { winner });
        game_ended_state.ended = true;
    }
}

/// Component marker for win notification UI
#[derive(Component)]
pub struct WinNotificationUI;

#[derive(Component)]
pub(crate) struct PlayAgainButton;

#[derive(Component)]
pub(crate) struct ExitButton;

/// System to show win notification when game ends
pub(crate) fn show_win_notification(
    mut commands: Commands,
    mut game_ended_events: EventReader<GameEnded>,
) {
    for event in game_ended_events.read() {
        let winner_text = match event.winner {
            Some(Player::One) => "Player One (Red) Wins!",
            Some(Player::Two) => "Player Two (Black) Wins!",
            None => "It's a Draw!",
        };

        let winner_color = match event.winner {
            Some(Player::One) => Color::srgb(0.8, 0.1, 0.1),
            Some(Player::Two) => Color::srgb(0.1, 0.1, 0.1),
            None => Color::srgb(0.5, 0.5, 0.5),
        };

        // Create overlay
        commands
            .spawn((
                NodeBundle {
                    style: Style {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
                    z_index: ZIndex::Global(100),
                    ..default()
                },
                WinNotificationUI,
            ))
            .with_children(|parent| {
                // Notification card
                parent
                    .spawn(NodeBundle {
                        style: Style {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            padding: UiRect::all(Val::Px(40.0)),
                            row_gap: Val::Px(20.0),
                            ..default()
                        },
                        background_color: BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
                        border_radius: BorderRadius::all(Val::Px(10.0)),
                        ..default()
                    })
                    .with_children(|parent| {
                        // Winner text
                        parent.spawn(TextBundle::from_section(
                            winner_text,
                            TextStyle {
                                font_size: 48.0,
                                color: winner_color,
                                ..default()
                            },
                        ));

                        // Buttons container
                        parent
                            .spawn(NodeBundle {
                                style: Style {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(20.0),
                                    margin: UiRect::top(Val::Px(20.0)),
                                    ..default()
                                },
                                ..default()
                            })
                            .with_children(|parent| {
                                // Play Again button
                                parent
                                    .spawn((
                                        ButtonBundle {
                                            style: Style {
                                                width: Val::Px(150.0),
                                                height: Val::Px(50.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            background_color: BackgroundColor(Color::srgb(0.2, 0.6, 0.2)),
                                            ..default()
                                        },
                                        PlayAgainButton,
                                    ))
                                    .with_children(|parent| {
                                        parent.spawn(TextBundle::from_section(
                                            "Play Again",
                                            TextStyle {
                                                font_size: 20.0,
                                                color: Color::WHITE,
                                                ..default()
                                            },
                                        ));
                                    });

                                // Exit button
                                parent
                                    .spawn((
                                        ButtonBundle {
                                            style: Style {
                                                width: Val::Px(150.0),
                                                height: Val::Px(50.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            background_color: BackgroundColor(Color::srgb(0.6, 0.2, 0.2)),
                                            ..default()
                                        },
                                        ExitButton,
                                    ))
                                    .with_children(|parent| {
                                        parent.spawn(TextBundle::from_section(
                                            "Admit Defeat",
                                            TextStyle {
                                                font_size: 20.0,
                                                color: Color::WHITE,
                                                ..default()
                                            },
                                        ));
                                    });
                            });
                    });
            });
    }
}

/// System to handle button interactions
pub(crate) fn handle_win_notification_buttons(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, Option<&PlayAgainButton>, Option<&ExitButton>),
        Changed<Interaction>,
    >,
    mut game_res: ResMut<DraughtsGameResource>,
    mut game_ended_state: ResMut<GameEndedState>,
    mut move_history: ResMut<MoveHistory>,
    mut commands: Commands,
    notification_query: Query<Entity, With<WinNotificationUI>>,
    pieces_query: Query<Entity, With<DraughtsPieceEntity>>,
    mut app_exit_events: EventWriter<AppExit>,
) {
    for (interaction, mut background_color, play_again, exit) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                if play_again.is_some() {
                    info!("Play Again pressed");
                    
                    // Reset the game state
                    game_res.state = game_res.game.new_game();
                    game_ended_state.ended = false;
                    move_history.clear();
                    
                    // Remove all existing pieces
                    for entity in pieces_query.iter() {
                        commands.entity(entity).despawn_recursive();
                    }
                    
                    // Remove notification
                    for entity in notification_query.iter() {
                        commands.entity(entity).despawn_recursive();
                    }
                    
                    // Note: Pieces will be respawned by render_pieces_system on next frame
                } else if exit.is_some() {
                    info!("Exit pressed");
                    app_exit_events.send(AppExit::Success);
                }
            }
            Interaction::Hovered => {
                if play_again.is_some() {
                    background_color.0 = Color::srgb(0.25, 0.7, 0.25);
                } else if exit.is_some() {
                    background_color.0 = Color::srgb(0.7, 0.25, 0.25);
                }
            }
            Interaction::None => {
                if play_again.is_some() {
                    background_color.0 = Color::srgb(0.2, 0.6, 0.2);
                } else if exit.is_some() {
                    background_color.0 = Color::srgb(0.6, 0.2, 0.2);
                }
            }
        }
    }
}
