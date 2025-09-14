#[derive(PartialEq, Eq)]
pub enum Command {
    RotateLeft,
    RotateRight,
    Accelerate,
    Fire,
    Quit,
    Pause,
    Play,
}

pub trait InputController {
    fn poll(&mut self) -> Vec<Command>;
}

pub struct SdlController<'a> {
    pump: &'a mut sdl2::EventPump,
}

impl<'a> SdlController<'a> {
    pub fn new(controller: &'a mut sdl2::EventPump) -> Self {
        return SdlController { pump: controller };
    }
}

impl<'a> InputController for SdlController<'a> {
    fn poll(&mut self) -> Vec<Command> {
        let mut res: Vec<Command> = Vec::new();

        for event in self.pump.poll_iter() {
            match event {
                sdl2::event::Event::Quit { .. } => {
                    res.push(Command::Quit);
                }
                _ => {}
            }
        }

        let keyboard = self.pump.keyboard_state();

        if keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::Left)
            || keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::A)
        {
            res.push(Command::RotateLeft);
        }
        if keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::Right)
            || keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::D)
        {
            res.push(Command::RotateRight);
        }
        if keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::Up)
            || keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::W)
        {
            res.push(Command::Accelerate);
        }
        if keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::Space) {
            res.push(Command::Fire)
        }
        if keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::Escape) {
            res.push(Command::Pause)
        }
        if keyboard.is_scancode_pressed(sdl2::keyboard::Scancode::Return) {
            res.push(Command::Play)
        }

        res
    }
}
