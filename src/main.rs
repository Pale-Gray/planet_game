use crate::planet_game::PlanetGame;

mod input;
mod planet_game;
mod rendering;
mod scene;
mod sdl;

fn main() {
    let mut planet_game = PlanetGame::new();
    planet_game.run();
}
