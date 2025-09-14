use std::time::{Duration, Instant};

use crate::asteroid::{Asteroid, AsteroidConstructor};
use crate::core::colour::RGB;
use crate::core::input::{Command, InputController};
use crate::core::renderer::Renderer;
use crate::laser::Laser;
use crate::player::Player;

#[derive(PartialEq)]
pub enum State {
    Playing,
    Paused,
    GameOver,
}

pub struct GameState {
    pub running: bool,
    pub state: State,
    pub player: Player,
    pub asteroids: Vec<Asteroid>,
    screen_width: u32,
    screen_height: u32,
    lasers: Vec<Laser>,
    n_parent_asteroids: usize,
    max_parent_asteroids: usize,
    max_lasers: usize,
    last_fired_time: Instant,
    firing_interval: Duration,
}

impl GameState {
    pub fn new(screen_width: u32, screen_height: u32) -> Self {
        GameState {
            screen_width,
            screen_height,
            running: true,
            state: State::Playing,
            asteroids: Vec::new(),
            player: Player::new(screen_width as f64 / 2.0, screen_height as f64 / 2.0),
            lasers: Vec::new(),
            n_parent_asteroids: 0,
            max_parent_asteroids: 7,
            max_lasers: 64,
            last_fired_time: Instant::now(),
            firing_interval: Duration::from_millis(350),
        }
    }

    pub fn run(
        &mut self,
        controller: &mut impl InputController,
        renderer: &mut impl Renderer,
    ) -> Result<(), String> {
        let black = RGB::BLACK;

        while self.running {
            renderer.set_colour(black);
            renderer.clear();

            match self.state {
                State::Playing => {
                    self.update(controller);
                    self.draw(renderer)?;
                }
                State::Paused => {
                    self.handle_menu_input(controller);
                    self.draw(renderer)?;
                }
                State::GameOver => {
                    self.handle_menu_input(controller);
                    renderer.draw_game_over_screen(self.player.score)?;
                }
            }

            renderer.present();
        }
        Ok(())
    }

    pub fn update(&mut self, controller: &mut impl InputController) {
        self.handle_player_input(controller);
        self.add_asteroids();
        for asteroid in self.asteroids.iter_mut() {
            asteroid.update(self.screen_width, self.screen_height)
        }
        self.player.update(self.screen_width, self.screen_height);
        self.update_lasers();
        self.handle_asteroid_hits();
        self.handle_player_collision();
    }

    pub fn draw(&self, renderer: &mut impl Renderer) -> Result<(), String> {
        let white = RGB::WHITE;

        self.player.draw(renderer, white)?;
        self.player.draw_score(renderer, white)?;
        self.player.draw_lives(renderer, self.screen_width, white)?;

        for asteroid in &self.asteroids {
            asteroid.draw(renderer, white)?;
        }

        for laser in &self.lasers {
            laser.draw(renderer, white)?;
        }

        if self.state == State::Paused {
            self.draw_paused_screen(renderer, white)?;
        }

        renderer.present();
        Ok(())
    }

    pub fn update_lasers(&mut self) {
        self.lasers.retain(|laser| {
            laser.x >= 0.0 && laser.x <= 800.0 && laser.y >= 0.0 && laser.y <= 600.0
        });

        for laser in self.lasers.iter_mut() {
            laser.update();
        }
    }

    pub fn add_asteroids(&mut self) {
        while self.n_parent_asteroids < self.max_parent_asteroids {
            let asteroid = AsteroidConstructor::new(self.screen_width, self.screen_height)
                .parent(true)
                .build();
            self.asteroids.push(asteroid);
            self.n_parent_asteroids += 1;
        }
    }

    pub fn handle_asteroid_hits(&mut self) {
        let mut asteroids_to_destroy = Vec::new();
        let mut asteroids_to_spawn = Vec::new();
        let mut lasers_to_remove = Vec::new();

        for (laser_index, laser) in self.lasers.iter().enumerate() {
            for (index, asteroid) in self.asteroids.iter().enumerate() {
                if asteroid.is_hit(laser.x, laser.y) {
                    asteroids_to_destroy.push(index);
                    lasers_to_remove.push(laser_index);
                    self.player.increment_score();
                    if asteroid.parent {
                        self.n_parent_asteroids -= 1;
                        asteroids_to_spawn.push(index);
                    }
                }
            }
        }

        for index in asteroids_to_spawn.into_iter() {
            if let Some(asteroid) = self.asteroids.get(index) {
                let child_1 = asteroid.generate_child(self.screen_width, self.screen_height);
                let child_2 = asteroid.generate_child(self.screen_width, self.screen_height);
                self.asteroids.push(child_1);
                self.asteroids.push(child_2);
            }
        }

        for index in asteroids_to_destroy.into_iter().rev() {
            self.destroy_asteroid(index);
        }

        for index in lasers_to_remove.into_iter().rev() {
            self.remove_laser(index);
        }
    }

    pub fn handle_player_collision(&mut self) {
        for asteroid in self.asteroids.iter() {
            if asteroid.is_colliding(&self.player.vertices) {
                self.player.hit(self.screen_width, self.screen_height);
                if self.player.is_dead() {
                    self.state = State::GameOver
                }
            }
        }
    }

    pub fn toggle_paused(&mut self) {
        if self.state == State::Playing {
            self.state = State::Paused
        } else if self.state == State::Paused {
            self.state = State::Playing
        }
    }

    pub fn draw_paused_screen(
        &self,
        renderer: &mut impl Renderer,
        color: RGB,
    ) -> Result<(), String> {
        let text = "PAUSED";
        let x_offset = -50;
        let y_offset = -20;
        let position: (i32, i32) = (
            (0.5 * self.screen_width as f32) as i32 + x_offset,
            (0.5 * self.screen_height as f32) as i32 + y_offset,
        );
        renderer.draw_text(&text, color, position)?;
        Ok(())
    }

    pub fn reset(&mut self) {
        self.asteroids.clear();
        self.lasers.clear();
        self.player.reset(self.screen_width, self.screen_height);
    }

    fn destroy_asteroid(&mut self, index: usize) {
        self.asteroids.remove(index);
    }

    fn remove_laser(&mut self, index: usize) {
        self.lasers.remove(index);
    }

    fn fire_laser(&mut self) {
        if self.last_fired_time.elapsed() >= self.firing_interval {
            if self.lasers.len() < self.max_lasers {
                self.lasers.push(self.player.fire());
                self.last_fired_time = Instant::now();
            }
        }
    }
 
    fn handle_menu_input(&mut self, controller: &mut impl InputController) {
        for cmd in controller.poll() {
            match cmd {
                Command::Pause => self.toggle_paused(),
                Command::Play => self.start_new_game(),
                Command::Quit => self.running = false,
                _ => {},
            }
        }
    }

    fn handle_player_input(&mut self, controller: &mut impl InputController) {
        for cmd in controller.poll() {
            match cmd {
                Command::RotateLeft => self.player.rotate_left(),
                Command::RotateRight => self.player.rotate_right(),
                Command::Accelerate => self.player.accelerate(),
                Command::Fire => self.fire_laser(),
                Command::Quit => self.running = false,
                Command::Pause => self.toggle_paused(),
                Command::Play => self.start_new_game(),
            }
        }

        if !controller.poll().contains(&Command::Accelerate) {
            self.player.deccelerate();
        }
    }

    fn start_new_game(&mut self) {
        if self.state == State::GameOver {
            self.reset();
            self.state = State::Playing;
        }
    }
}
