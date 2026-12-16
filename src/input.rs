use std::{collections::HashMap, rc::Rc};

use glam::Vec2;

use crate::sdl::{self, Context, Event::Keyboard};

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
    pub fn new(down: bool) -> Self {
        Self {
            previous: false,
            current: down,
        }
    }

    pub fn push(&mut self, down: bool) {
        self.previous = self.current;
        self.current = down;
    }

    pub fn down(&self) -> bool {
        self.current
    }

    pub fn pressed(&self) -> bool {
        self.current && !self.previous
    }

    pub fn released(&self) -> bool {
        !self.current && !self.previous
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
    pub fn new(down: bool) -> Self {
        Self {
            previous: false,
            current: down,
        }
    }

    pub fn push(&mut self, down: bool) {
        self.previous = self.current;
        self.current = down;
    }

    pub fn down(&self) -> bool {
        self.current
    }

    pub fn pressed(&self) -> bool {
        self.current && !self.previous
    }

    pub fn released(&self) -> bool {
        !self.current && !self.previous
    }
}

struct MouseMotionState {
    position: Vec2,
    delta: Vec2,
    scroll: Vec2,
}

impl MouseMotionState {
    pub fn new() -> Self {
        Self {
            position: Vec2::ZERO,
            delta: Vec2::ZERO,
            scroll: Vec2::ZERO,
        }
    }
}

pub struct InputState {
    key_states: HashMap<sdl::Keycode, KeyState>,
    mouse_button_states: HashMap<sdl::MouseButton, MouseButtonState>,
    mouse_motion_state: MouseMotionState,
}

impl InputState {
    pub fn new() -> Self {
        Self {
            key_states: HashMap::new(),
            mouse_button_states: HashMap::new(),
            mouse_motion_state: MouseMotionState::new(),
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
            key_state.push(false);
        }

        for mouse_button_state in self.mouse_button_states.values_mut() {
            mouse_button_state.push(false);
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
        self.mouse_motion_state.delta = delta;
    }

    pub fn update_mouse_scroll(&mut self, scroll: Vec2) {
        self.mouse_motion_state.scroll = scroll;
    }
}
