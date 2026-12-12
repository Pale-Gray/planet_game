use crate::planet_game::PlanetGame;

mod rendering;
mod planet_game;
mod sdl;

fn main() {
    let mut planet_game = PlanetGame::new();
    planet_game.run();
}
