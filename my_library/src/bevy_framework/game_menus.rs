use super::{MenuAssets, MenuResource};
use bevy::{
    app::AppExit, 
    prelude::*, 
    ecs::{
        message::Message,
    }};
use bevy::state::state::FreelyMutableState;

#[derive(Component)]
pub(crate) struct MenuElement;

pub(crate) fn setup<T>(
  state: Res<State<T>>,
  mut commands: Commands,
  menu_resource: Res<MenuResource<T>>,
  asset_server: Res<AssetServer>
) where
  T: States,
{
  let menu_assets = MenuAssets {
    main_menu: asset_server.load("main_menu.png"),
    game_over: asset_server.load("game_over.png"),
  };
  let current_state = state.get();
  let menu_graphic = {
    if menu_resource.menu_state == *current_state {
      menu_assets.main_menu.clone()
    } else if menu_resource.game_end_state == *current_state {
      menu_assets.game_over.clone()
    } else {
      panic!("Unknown menu state")
    }
  };


  commands.spawn(( 
    Sprite::from_image(menu_graphic.clone()),
    Transform::from_xyz(0.0, 0.0, 1.0),
    MenuElement,
  ));
}

pub(crate) fn run<T>(
  keyboard: Res<ButtonInput<KeyCode>>,
  mut exit: MessageWriter<AppExit>,
  current_state: Res<State<T>>,
  mut state: ResMut<NextState<T>>,
  menu_resource: Res<MenuResource<T>>,
) where
  T: States + FromWorld + FreelyMutableState,
{
  let current = current_state.get().clone();
  if current == menu_resource.menu_state {
      if keyboard.just_pressed(KeyCode::KeyP) {
        state.set(menu_resource.game_start_state.clone());
      } else if keyboard.just_pressed(KeyCode::KeyQ) {
        exit.write(AppExit::Success);
      }
    }
    else if current == menu_resource.game_end_state {
      if keyboard.just_pressed(KeyCode::KeyM) {
        state.set(menu_resource.menu_state.clone());
      } else if keyboard.just_pressed(KeyCode::KeyQ) {
        exit.write(AppExit::Success);
      }
    }
}
