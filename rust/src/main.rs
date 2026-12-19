use bevy::prelude::*; // con esto accedo a las funciones de beby
use bevy::app::AppExit;
use bevy::ui_widgets::{Activate, ActivateOnPress, Button};

/* Status: permite utilizar el enum como estado de beby
Debug: Permite imprimir el estado paa depuracionn
Clone: Permite clonar el valor
Copy: Permiite copiado sin tranferir su propiedad
Default: define un valor predeterminado
PartialEq: permite comparar estados
Eq: indica que la igualdad esta completa
Hash: Permite utilizar el valor en estructuras basadas en hash */
#[derive(States, Debug, Clone, Copy,  Default, PartialEq, Eq, Hash )]
enum GameState {
    #[default] // indica cual es el estado inicial
    MainMenu,
    Options,
    Exit,
    Playing,
    Paused
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>() // tambien se puede usando insert_state(GameState::Playing)
        .add_systems(Startup, setup)
        .add_systems(OnEnter(GameState::MainMenu), main_menu)
        .add_systems(OnEnter(GameState::Options), option_menu)
        .add_systems(OnEnter(GameState::Exit), exit_menu)
        .add_systems(OnEnter(GameState::Playing), game)
        .add_systems(OnEnter(GameState::Paused), pause_menu)
        .run();
}

// funcion en lla cual se coloca lo necesario para iniciar el juego
fn setup(mut commands: Commands) {
    commands.spawn(Camera2d); // crea una camara para poder ver el contenido de la pantalla
}

// blunde es una agrupacion de componentes que se puede insertar en una entidad, en este caso se creo una funcion reutilizable para construir todos los componentes necesarios para construir un boton
fn button_decoration(label: &str) -> impl Bundle {
    (
        Button,
        ActivateOnPress,
        Node {
            width: px(250),
            height: px(60),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.2, 0.2, 0.25)),
        children![(
            Text::new(label.to_owned()),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(Color::WHITE),
        )]
        )
}

// funciones de los botones
fn go_to_game(_event: On<Activate>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::Playing);
}
fn go_to_pause(_event: On<Activate>, mut nex_state: ResMut<NextState<GameState>>) {
    nex_state.set(GameState::Paused);
}
fn go_to_main_menu(_event: On<Activate>, mut nex_state: ResMut<NextState<GameState>>) {
    nex_state.set(GameState::MainMenu);
}
fn go_to_options(_event: On<Activate>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::Options);
}
fn go_to_exit(_event: On<Activate>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::Exit);
}


// menu principal
fn main_menu(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(GameState::MainMenu), // hace que cuando se cambia de estado se elimine automaticamente sus hijos  y los que lo contiene
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(20),
            ..default()
        }
        ))
        .with_children(|parent| {
            // titulo
            parent.spawn((
                Text::new("DYSTOPY WORLD"),
                TextFont {
                    font_size: FontSize::Px(50.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                ));
            // botones
            parent.spawn(button_decoration("JUGAR")).observe(go_to_game);
            parent.spawn(button_decoration("OPCIONES")).observe(go_to_options);
            parent.spawn(button_decoration("SALIR")).observe(go_to_exit);
        });
}

// menu opciones
fn option_menu(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(GameState::Options), // hace que cuando se cambia de estado se elimine automaticamente sus hijos  y los que lo contiene
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(20),
            ..default()
        }
        ))
        .with_children(|parent| {
            // titulo
            parent.spawn((
                Text::new("OPCIONES"),
                TextFont {
                    font_size: FontSize::Px(50.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                ));
            parent.spawn(button_decoration("VOLVER")).observe(go_to_main_menu);
        });
}

// menu pausa
fn game(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(GameState::Playing), // hace que cuando se cambia de estado se elimine automaticamente sus hijos  y los que lo contiene
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(20),
            ..default()
        }
    ))
        .with_children(|parent| {
            // titulo
            parent.spawn((
                Text::new("JUGANDO"),
                TextFont {
                    font_size: FontSize::Px(50.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            parent.spawn(button_decoration("PAUSA")).observe(go_to_pause);
            parent.spawn(button_decoration("VOLVER")).observe(go_to_main_menu);
        });
}

// menu pausa
fn pause_menu(mut commands: Commands) {
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(20),
            ..default()
        }
    ))
        .with_children(|parent| {
            // titulo
            parent.spawn((
                Text::new("PAUSA"),
                TextFont {
                    font_size: FontSize::Px(50.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            parent.spawn(button_decoration("VOLVER")).observe(go_to_game);
        });
}
fn exit_menu(mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Succes);
}