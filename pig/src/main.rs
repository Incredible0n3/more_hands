use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use my_library::*;

#[derive(Resource)]
struct GameAssets {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

#[derive(Clone, Copy, Resource)]
struct Scores {
    player: usize,
    cpu: usize,
}

#[derive(Component)]
struct HandDie;

#[derive(Resource)]
struct HandTimer(Timer);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default, States)]
enum GamePhase {
    #[default]
    MainMenu,
    Start,
    Player,
    Cpu,
    End,
    GameOver,
}

#[derive(Component)]
pub struct GameElement;

#[derive(Resource)]
struct FinalScore(Scores);

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, |mut commands: Commands| {
        commands.spawn(Camera2d::default());
    });
    app.insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.2)));

    add_phase!(app, GamePhase, GamePhase::Start,   start => [setup], run => [start_game], exit => []);
    add_phase!(app, GamePhase, GamePhase::Player,  start => [], run => [ check_game_over ], exit => []);
    add_phase!(app, GamePhase, GamePhase::Cpu,     start => [], run => [cpu, check_game_over ], exit => []);
    add_phase!(app, GamePhase, GamePhase::End,     start => [], run => [end_game], exit => [cleanup::<GameElement>]);
    add_phase!(app, GamePhase, GamePhase::GameOver,start => [], run => [display_final_score], exit => []);

    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Pig".to_string(),
            resolution: (1024, 768).into(),
            ..default()
        }),
        ..default()
    }))
    .add_plugins(EguiPlugin::default())
    .add_plugins(GameStatePlugin::new(
        GamePhase::MainMenu,
        GamePhase::Start,
        GamePhase::GameOver,
    ))
    .add_plugins(random_plugin)
    .add_systems(EguiPrimaryContextPass, player)
    .add_systems(EguiPrimaryContextPass, display_score)
    .add_systems(EguiPrimaryContextPass, display_final_score)
    .run();
}

fn setup(
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    mut texture_atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {

    let texture = asset_server.load("dice.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::splat(52), 6, 1, None, None);
    let texture_atlas_layout = texture_atlas_layouts.add(layout);

    commands.insert_resource(GameAssets { image: texture, layout: texture_atlas_layout });
    commands.insert_resource(Scores { player: 0, cpu: 0 });
    commands.insert_resource(HandTimer(Timer::from_seconds(0.5, TimerMode::Repeating)));
}

fn display_score(
    scores: Option<Res<Scores>>, 
    mut contexts: EguiContexts, 
    current_state: Res<State<GamePhase>>,
) {
    if !matches!(*current_state.get(), GamePhase::Player | GamePhase::Cpu) {
        return;
    }
    let Some(scores) = scores else { return };
    let Ok(ctx) = contexts.ctx_mut() else { return };
    egui::Window::new("Total Scores").show(ctx, |ui| {
        ui.label(format!("Player: {}", scores.player));
        ui.label(format!("CPU: {}", scores.cpu));
    });
}

fn display_final_score(
    final_score: Option<Res<FinalScore>>, 
    mut contexts: EguiContexts,
    current_state: Res<State<GamePhase>>,
) {
    if *current_state.get() != GamePhase::GameOver {
        return;
    }
    let Some(scores) = final_score else { return };
    let Ok(ctx) = contexts.ctx_mut() else { return };

    egui::Window::new("Game Over").show(ctx, |ui| {
        ui.label(format!("Player: {}", scores.0.player));
        ui.label(format!("CPU: {}", scores.0.cpu));
        if scores.0.player > scores.0.cpu {
            ui.label("Player is the winner!");
        } else if scores.0.cpu > scores.0.player {
            ui.label("CPU is the winner!");
        } else {
            ui.label("It's a tie!");
        }
    });
}

fn player(
    hand_query: Query<Entity, With<HandDie>>,
    sprite_query: Query<&Sprite, With<HandDie>>,
    mut commands: Commands,
    rng: Res<RandomNumberGenerator>,
    assets: Option<Res<GameAssets>>,
    mut scores: Option<ResMut<Scores>>,
    mut state: ResMut<NextState<GamePhase>>,
    mut contexts: EguiContexts,
) {
    let (Some(assets), Some(mut scores)) = (assets, scores) else { return };
    let Ok(ctx) = contexts.ctx_mut() else { return };

    egui::Window::new("Play Options").show(ctx, |ui| {
        let hand_score: usize = sprite_query
            .iter()
            .filter_map(|s| s.texture_atlas.as_ref())
            .map(|a| a.index as usize + 1)
            .sum();

        ui.label(format!("Score for this hand: {hand_score}"));

        // === FIX: Use .clicked() only once and store the action ===
        let mut roll_clicked = false;
        let mut pass_clicked = false;
        
        if ui.button("Roll Dice").clicked() {
            roll_clicked = true;
        }

        if ui.button("Pass - Keep Hand Score").clicked() {
            pass_clicked = true;
        }

     // Handle actions after UI is built
        if roll_clicked {
            let new_roll = rng.range(1..=6);
            if new_roll == 1 {
                clear_die(hand_query, &mut commands);
                state.set(GamePhase::Cpu);
            } else {
                spawn_die(&hand_query, &mut commands, &assets, new_roll, Color::WHITE);
            }
        }

        if pass_clicked {
            let hand_total: usize = sprite_query
                .iter()
                .filter_map(|s| s.texture_atlas.as_ref())
                .map(|a| a.index as usize + 1)
                .sum();

            scores.player += hand_total;
            clear_die(hand_query, &mut commands);
            state.set(GamePhase::Cpu);
        }
    });
}

fn start_game(mut state: ResMut<NextState<GamePhase>>) {
    state.set(GamePhase::Player);
}

fn end_game(mut state: ResMut<NextState<GamePhase>>, scores: Res<Scores>, mut commands: Commands) {
    commands.insert_resource(FinalScore(*scores));
    state.set(GamePhase::GameOver);
}

fn check_game_over(scores: Res<Scores>, mut state: ResMut<NextState<GamePhase>>) {
    if scores.player >= 100 || scores.cpu >= 100 {
        state.set(GamePhase::End);
    }
}

fn cpu(
    hand_query: Query<Entity, With<HandDie>>,
    sprite_query: Query<&Sprite, With<HandDie>>,
    mut state: ResMut<NextState<GamePhase>>,
    mut scores: ResMut<Scores>,
    rng: Res<RandomNumberGenerator>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut timer: ResMut<HandTimer>,
    time: Res<Time>,
) {
    timer.0.tick(time.delta());

    if timer.0.just_finished() {
        let hand_total: usize = sprite_query
            .iter()
            .filter_map(|sprite| sprite.texture_atlas.as_ref())
            .map(|atlas| atlas.index as usize + 1)
            .sum();

        if hand_total < 20 && scores.cpu + hand_total < 100 {
            let new_roll = rng.range(1..=6);
            if new_roll == 1 {
                clear_die(hand_query, &mut commands);
                state.set(GamePhase::Player);
            } else {
                spawn_die(
                    &hand_query,
                    &mut commands,
                    &assets,
                    new_roll,
                    Color::srgba(0.0, 0.0, 1.0, 1.0),
                );
            }
        } else {
            scores.cpu += hand_total;
            clear_die(hand_query, &mut commands);
            state.set(GamePhase::Player);
        }
    }
}

fn clear_die(query: Query<Entity, With<HandDie>>, commands: &mut Commands) {
    for e in &query {
        commands.entity(e).despawn();
    }
}

fn spawn_die(
    hand_query: &Query<Entity, With<HandDie>>,
    commands: &mut Commands,
    assets: &GameAssets,
    new_roll: usize,
    color: Color,
) {
    let count = hand_query.iter().count() as f32;
    let x = count * 52.0 - 400.0;

    let sprite = Sprite::from_atlas_image(
        assets.image.clone(),
        TextureAtlas {
            layout: assets.layout.clone(),
            index: new_roll.saturating_sub(1),
        },
    );

    commands.spawn((sprite, Transform::from_xyz(x, 60.0, 1.0), HandDie, GameElement));
}