use std::{collections::HashMap, rc::Rc};

use glam::Vec2;
use sdl3_sys::mouse::{SDL_GetWindowRelativeMouseMode, SDL_SetWindowRelativeMouseMode};

use crate::sdl;

#[derive(Clone)]
struct MouseButtonState {
    previous: bool,
    current: bool,
}

impl Default for MouseButtonState {
    fn default() -> Self {
        Self {
            previous: false,
            current: false,
        }
    }
}

impl MouseButtonState {
    fn new(down: bool) -> Self {
        Self {
            previous: false,
            current: down,
        }
    }

    fn push(&mut self, down: bool) {
        self.previous = self.current;
        self.current = down;
    }

    fn down(&self) -> bool {
        self.current
    }

    fn pressed(&self) -> bool {
        self.current && !self.previous
    }
}

#[derive(Clone)]
struct KeyState {
    previous: bool,
    current: bool,
}

impl Default for KeyState {
    fn default() -> Self {
        Self {
            previous: false,
            current: false,
        }
    }
}

impl KeyState {
    fn new(down: bool) -> Self {
        Self {
            previous: false,
            current: down,
        }
    }

    fn push(&mut self, down: bool) {
        self.previous = self.current;
        self.current = down;
    }

    fn down(&self) -> bool {
        self.current
    }

    fn pressed(&self) -> bool {
        self.current && !self.previous
    }
}

struct MouseMotionState {
    position: Vec2,
    delta: Vec2,
    scroll: Vec2,
}

impl MouseMotionState {
    fn new() -> Self {
        Self {
            position: Vec2::ZERO,
            delta: Vec2::ZERO,
            scroll: Vec2::ZERO,
        }
    }
}

struct Action {
    keys: Vec<sdl::Keycode>,
    buttons: Vec<sdl::MouseButton>,
}

impl Action {
    fn new(keys: Option<Vec<sdl::Keycode>>, buttons: Option<Vec<sdl::MouseButton>>) -> Self {
        Self {
            keys: keys.unwrap_or_default(),
            buttons: buttons.unwrap_or_default(),
        }
    }

    fn down(&self, input_state: &InputState) -> bool {
        self.keys
            .iter()
            .find(|&&key| input_state.key_down(key))
            .is_some()
            | self
                .buttons
                .iter()
                .find(|&&button| input_state.mouse_button_down(button))
                .is_some()
    }

    fn pressed(&self, input_state: &InputState) -> bool {
        self.keys
            .iter()
            .find(|&&key| input_state.key_pressed(key))
            .is_some()
            | self
                .buttons
                .iter()
                .find(|&&button| input_state.mouse_button_pressed(button))
                .is_some()
    }
}

pub struct InputState {
    actions: HashMap<String, Action>,
    key_states: HashMap<sdl::Keycode, KeyState>,
    mouse_button_states: HashMap<sdl::MouseButton, MouseButtonState>,
    mouse_motion_state: MouseMotionState,
    sdl_context: Rc<sdl::Context>,
    window: Rc<sdl::Window>,
}

impl InputState {
    pub fn new(sdl_context: Rc<sdl::Context>, window: Rc<sdl::Window>) -> Self {
        Self {
            actions: HashMap::new(),
            key_states: HashMap::new(),
            mouse_button_states: HashMap::new(),
            mouse_motion_state: MouseMotionState::new(),
            sdl_context,
            window,
        }
    }

    pub fn add_action(
        &mut self,
        name: &str,
        keys: Option<Vec<sdl::Keycode>>,
        buttons: Option<Vec<sdl::MouseButton>>,
    ) {
        self.actions
            .insert(String::from(name), Action::new(keys, buttons));
    }

    pub fn action_down(&self, action: &str) -> bool {
        if let Some(action) = self.actions.get(action) {
            action.down(self)
        } else {
            println!("action \"{}\" is not defined", action);

            false
        }
    }

    pub fn action_pressed(&self, action: &str) -> bool {
        if let Some(action) = self.actions.get(action) {
            action.pressed(self)
        } else {
            println!("action \"{}\" is not defined", action);

            false
        }
    }

    pub fn key_down(&self, key: sdl::Keycode) -> bool {
        self.key_states
            .get(&key)
            .cloned()
            .unwrap_or_default()
            .down()
    }

    pub fn key_pressed(&self, key: sdl::Keycode) -> bool {
        self.key_states
            .get(&key)
            .cloned()
            .unwrap_or_default()
            .pressed()
    }

    pub fn mouse_button_down(&self, mouse_button: sdl::MouseButton) -> bool {
        self.mouse_button_states
            .get(&mouse_button)
            .cloned()
            .unwrap_or_default()
            .down()
    }

    pub fn mouse_button_pressed(&self, mouse_button: sdl::MouseButton) -> bool {
        self.mouse_button_states
            .get(&mouse_button)
            .cloned()
            .unwrap_or_default()
            .pressed()
    }

    pub fn mouse_position(&self) -> Vec2 {
        self.mouse_motion_state.position
    }

    pub fn mouse_delta(&self) -> Vec2 {
        self.mouse_motion_state.delta
    }

    pub fn mouse_scroll(&self) -> Vec2 {
        self.mouse_motion_state.scroll
    }

    pub fn poll(&mut self) {
        for key_state in self.key_states.values_mut() {
            key_state.push(key_state.current);
        }

        for mouse_button_state in self.mouse_button_states.values_mut() {
            mouse_button_state.push(mouse_button_state.current);
        }

        self.mouse_motion_state.delta = Vec2::ZERO;
        self.mouse_motion_state.scroll = Vec2::ZERO;
    }

    pub fn update_key_state(&mut self, key: sdl::Keycode, down: bool) {
        if let Some(mut key_state) = self.key_states.insert(key, KeyState::new(down)) {
            key_state.current = down;

            self.key_states.insert(key, key_state);
        }
    }

    pub fn update_mouse_button_state(&mut self, mouse_button: sdl::MouseButton, down: bool) {
        if let Some(mut mouse_button_state) = self
            .mouse_button_states
            .insert(mouse_button, MouseButtonState::new(down))
        {
            mouse_button_state.current = down;

            self.mouse_button_states
                .insert(mouse_button, mouse_button_state);
        }
    }

    pub fn update_mouse_motion(&mut self, position: Vec2, delta: Vec2) {
        self.mouse_motion_state.position = position;
        self.mouse_motion_state.delta += delta;
    }

    pub fn update_mouse_scroll(&mut self, scroll: Vec2) {
        self.mouse_motion_state.scroll += scroll;
    }
}
