mod player;
mod laser;
mod asteroid;
mod game_state;
mod utils;
mod core;

use core::{colour::RGB, input::{SdlController, TerminalController}, renderer::{Renderer, SdlRenderer, TerminalRenderer}};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

use game_state::{GameState, State};

fn main() -> Result<(), String> {
    enable_raw_mode().map_err(|e| e.to_string())?;
    let mut renderer = TerminalRenderer::new();
    let mut game_state = GameState::new(renderer.width() as u32, renderer.height() as u32);
    let mut controller = TerminalController::new();

    // let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;
    // let font_path = "./src/assets/font/HomeVideoBold-R90Dv.ttf";
    // let font: sdl2::ttf::Font<'_, '_> = ttf_context.load_font(font_path, 32)?;
    //
    // let screen_width = 800;
    // let screen_height = 600;
    //
    // let sdl_context = sdl2::init()?;
    // let video_subsystem = sdl_context.video()?;
    // let window = video_subsystem.window("Asteroids", screen_width, screen_height)
    //     .build()
    //     .unwrap();
    //
    // let mut canvas = window.into_canvas()
    //     .build()
    //     .unwrap();
    // let mut renderer = SdlRenderer::new(&mut canvas, &font, screen_width, screen_height);
    //
    // let mut event_queue = sdl_context.event_pump().unwrap();
    // let mut controller = SdlController::new(&mut event_queue);
    // let mut game_state = GameState::new(screen_width, screen_height);

    let black = RGB::BLACK;
    while game_state.running {
        renderer.set_colour(black);
        renderer.clear();

        match game_state.state {
            State::Playing => {
                game_state.update(&mut controller);
                game_state.draw(&mut renderer)?;
            }
            State::Paused => {
                game_state.draw(&mut renderer)?;
            }
            State::GameOver => {
                let renderer_ref = &mut renderer;
                renderer_ref.draw_game_over_screen(game_state.player.score)?;
            }
        }

        renderer.present();
    }

    Ok(())
}
