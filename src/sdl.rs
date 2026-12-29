#![allow(unused)]

use std::{cell::RefCell, rc::Rc};
use std::{
    ffi::{CStr, CString},
    os::raw::c_void,
    str::FromStr,
};

use ash::vk;
use sdl3_sys::{
    audio::SDL_AudioDeviceID,
    camera::SDL_CameraID,
    error::SDL_GetError,
    events::{SDL_Event, SDL_EventType, SDL_PollEvent, SDL_WaitEvent},
    init::{SDL_Init, SDL_InitFlags, SDL_Quit},
    joystick::SDL_JoystickID,
    keyboard::{SDL_GetKeyName, SDL_KeyboardID},
    keycode::{SDL_Keycode, SDL_Keymod},
    mouse::{
        SDL_GetWindowRelativeMouseMode, SDL_MouseButtonFlags, SDL_MouseID, SDL_MouseWheelDirection,
        SDL_SetWindowRelativeMouseMode,
    },
    pen::{SDL_PenAxis, SDL_PenDeviceType, SDL_PenID, SDL_PenInputFlags},
    power::SDL_PowerState,
    rect::SDL_Rect,
    scancode::SDL_Scancode,
    sensor::SDL_SensorID,
    stdinc::SDL_free,
    timer::SDL_GetTicks,
    touch::{SDL_FingerID, SDL_TouchID},
    video::{
        SDL_CreateWindow, SDL_DisplayID, SDL_DisplayMode, SDL_GetDisplayBounds, SDL_GetDisplays,
        SDL_GetPrimaryDisplay, SDL_GetWindowID, SDL_GetWindowSizeInPixels, SDL_HideWindow,
        SDL_SetWindowFullscreen, SDL_SetWindowFullscreenMode, SDL_SetWindowSize,
        SDL_SetWindowTitle, SDL_ShowWindow, SDL_Window, SDL_WindowFlags, SDL_WindowID,
    },
    vulkan::SDL_Vulkan_CreateSurface,
};

pub type InitFlags = SDL_InitFlags;
pub type WindowFlags = SDL_WindowFlags;
pub type EventType = SDL_EventType;
pub type DisplayID = SDL_DisplayID;
pub type WindowID = SDL_WindowID;
pub type KeyboardID = SDL_KeyboardID;
pub type Scancode = SDL_Scancode;
pub type Keycode = SDL_Keycode;
pub type Keymod = SDL_Keymod;
pub type MouseID = SDL_MouseID;
pub type MouseButtonFlags = SDL_MouseButtonFlags;
pub type MouseWheelDirection = SDL_MouseWheelDirection;
pub type JoystickID = SDL_JoystickID;
pub type PowerState = SDL_PowerState;
pub type AudioDeviceID = SDL_AudioDeviceID;
pub type CameraID = SDL_CameraID;
pub type SensorID = SDL_SensorID;
pub type TouchID = SDL_TouchID;
pub type FingerID = SDL_FingerID;
pub type PenID = SDL_PenID;
pub type PenInputFlags = SDL_PenInputFlags;
pub type PenDeviceType = SDL_PenDeviceType;
pub type PenAxis = SDL_PenAxis;
pub type DisplayMode = SDL_DisplayMode;
pub type Rect = SDL_Rect;
pub type SDLResult<T> = Result<T, String>;

#[derive(Eq, PartialEq, Hash, Clone, Copy)]
pub enum MouseButton {
    Unknown,
    Left = 1,
    Middle = 2,
    Right = 3,
}

impl std::fmt::Display for MouseButton {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Left => write!(formatter, "Left"),
            Self::Middle => write!(formatter, "Middle"),
            Self::Right => write!(formatter, "Right"),
            Self::Unknown => write!(formatter, "Unknown"),
        }
    }
}

impl From<u8> for MouseButton {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::Left,
            2 => Self::Middle,
            3 => Self::Right,
            _ => Self::Unknown,
        }
    }
}

pub trait KeyName {
    fn name(&self) -> String;
}

impl KeyName for Keycode {
    fn name(&self) -> String {
        unsafe { string_from_ptr(SDL_GetKeyName(*self)) }
    }
}

#[derive(Debug)]
pub enum Event {
    Common {
        event_type: u32,
        timestamp: u64,
    },
    Display {
        event_type: EventType,
        timestamp: u64,
        display_id: DisplayID,
        data_1: i32,
        data_2: i32,
    },
    Window {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        data_1: i32,
        data_2: i32,
    },
    KeyboardDevice {
        event_type: EventType,
        timestamp: u64,
        which: KeyboardID,
    },
    Keyboard {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: KeyboardID,
        scancode: Scancode,
        key: Keycode,
        modifiers: Keymod,
        raw: u16,
        down: bool,
        repeat: bool,
    },
    TextEditing {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        text: String,
        start: i32,
        length: i32,
    },
    TextEditingCandidates {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        candidates: Vec<String>,
        num_candidates: i32,
        selected_candidate: i32,
        horizontal: bool,
    },
    TextInput {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        text: String,
    },
    MouseDevice {
        event_type: EventType,
        timestamp: u64,
        which: MouseID,
    },
    MouseMotion {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: MouseID,
        state: MouseButtonFlags,
        x: f32,
        y: f32,
        xrel: f32,
        yrel: f32,
    },
    MouseButton {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: MouseID,
        button: u8,
        down: bool,
        clicks: u8,
        x: f32,
        y: f32,
    },
    MouseWheel {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: MouseID,
        x: f32,
        y: f32,
        direction: MouseWheelDirection,
        mouse_x: f32,
        mouse_y: f32,
        integer_x: i32,
        integer_y: i32,
    },
    JoyDevice {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
    },
    JoyAxis {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        axis: u8,
        value: i16,
    },
    JoyBall {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        ball: u8,
        xrel: i16,
        yrel: i16,
    },
    JoyHat {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        hat: u8,
        value: u8,
    },
    JoyButton {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        button: u8,
        down: bool,
    },
    JoyBattery {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        state: PowerState,
        percent: i32,
    },
    GamepadDevice {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
    },
    GamepadAxis {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        axis: u8,
        value: i16,
    },
    GamepadButton {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        button: u8,
        down: bool,
    },
    GamepadTouchpad {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        touchpad: i32,
        finger: i32,
        x: f32,
        y: f32,
        pressure: f32,
    },
    GamepadSensor {
        event_type: EventType,
        timestamp: u64,
        which: JoystickID,
        sensor: i32,
        data: [f32; 3],
        sensor_timestamp: u64,
    },
    AudioDevice {
        event_type: EventType,
        timestamp: u64,
        which: AudioDeviceID,
        recording: bool,
    },
    CameraDevice {
        event_type: EventType,
        timestamp: u64,
        which: CameraID,
    },
    Sensor {
        event_type: EventType,
        timestamp: u64,
        which: SensorID,
        data: [f32; 6],
        sensor_timestamp: u64,
    },
    Quit {
        event_type: EventType,
        timestamp: u64,
    },
    User {
        event_type: u32,
        timestamp: u64,
        window_id: WindowID,
        code: i32,
        data_1: *mut c_void,
        data_2: *mut c_void,
    },
    TouchFinger {
        event_type: EventType,
        timestamp: u64,
        touch_id: TouchID,
        finger_id: FingerID,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        pressure: f32,
        window_id: WindowID,
    },
    PinchFinger {
        event_type: EventType,
        timestamp: u64,
        scale: f32,
        window_id: WindowID,
    },
    PenProximity {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: PenID,
        pen_state: PenInputFlags,
        device_type: PenDeviceType,
    },
    PenTouch {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: PenID,
        pen_state: PenInputFlags,
        x: f32,
        y: f32,
        eraser: bool,
        down: bool,
        device_type: PenDeviceType,
    },
    PenMotion {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: PenID,
        pen_state: PenInputFlags,
        x: f32,
        y: f32,
        device_type: PenDeviceType,
    },
    PenButton {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: PenID,
        pen_state: PenInputFlags,
        x: f32,
        y: f32,
        button: u8,
        down: bool,
        device_type: PenDeviceType,
    },
    PenAxis {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        which: PenID,
        pen_state: PenInputFlags,
        x: f32,
        y: f32,
        axis: PenAxis,
        value: f32,
        device_type: PenDeviceType,
    },
    Drop {
        event_type: EventType,
        timestamp: u64,
        window_id: WindowID,
        x: f32,
        y: f32,
        source: String,
        data: String,
    },
    Clipboard {
        event_type: EventType,
        timestamp: u64,
        owner: bool,
        num_mime_types: i32,
        mime_types: Vec<String>,
    },
}

impl From<SDL_Event> for Event {
    fn from(event: SDL_Event) -> Self {
        let event_type = event.event_type();

        unsafe {
            match event_type {
                SDL_EventType::AUDIO_DEVICE_ADDED
                | SDL_EventType::AUDIO_DEVICE_REMOVED
                | SDL_EventType::AUDIO_DEVICE_FORMAT_CHANGED => Self::AudioDevice {
                    event_type,
                    timestamp: event.adevice.timestamp,
                    which: event.adevice.which,
                    recording: event.adevice.recording,
                },
                SDL_EventType::CAMERA_DEVICE_ADDED
                | SDL_EventType::CAMERA_DEVICE_REMOVED
                | SDL_EventType::CAMERA_DEVICE_APPROVED
                | SDL_EventType::CAMERA_DEVICE_DENIED => Self::CameraDevice {
                    event_type,
                    timestamp: event.cdevice.timestamp,
                    which: event.cdevice.which,
                },
                SDL_EventType::CLIPBOARD_UPDATE => Self::Clipboard {
                    event_type,
                    timestamp: event.clipboard.timestamp,
                    owner: event.clipboard.owner,
                    num_mime_types: event.clipboard.num_mime_types,
                    mime_types: string_vec_from_mut_ptr_array(
                        event.clipboard.mime_types,
                        event.clipboard.num_mime_types as usize,
                    ),
                },
                SDL_EventType::DISPLAY_ORIENTATION
                | SDL_EventType::DISPLAY_USABLE_BOUNDS_CHANGED
                | SDL_EventType::DISPLAY_ADDED
                | SDL_EventType::DISPLAY_REMOVED
                | SDL_EventType::DISPLAY_MOVED
                | SDL_EventType::DISPLAY_CURRENT_MODE_CHANGED
                | SDL_EventType::DISPLAY_DESKTOP_MODE_CHANGED
                | SDL_EventType::DISPLAY_CONTENT_SCALE_CHANGED => Self::Display {
                    event_type,
                    timestamp: event.display.timestamp,
                    display_id: event.display.displayID,
                    data_1: event.display.data1,
                    data_2: event.display.data2,
                },
                SDL_EventType::GAMEPAD_ADDED
                | SDL_EventType::GAMEPAD_REMOVED
                | SDL_EventType::GAMEPAD_REMAPPED
                | SDL_EventType::GAMEPAD_UPDATE_COMPLETE
                | SDL_EventType::GAMEPAD_STEAM_HANDLE_UPDATED => Self::GamepadDevice {
                    event_type,
                    timestamp: event.gdevice.timestamp,
                    which: event.gdevice.which,
                },
                SDL_EventType::GAMEPAD_AXIS_MOTION => Self::GamepadAxis {
                    event_type,
                    timestamp: event.gaxis.timestamp,
                    which: event.gaxis.which,
                    axis: event.gaxis.axis,
                    value: event.gaxis.value,
                },
                SDL_EventType::GAMEPAD_BUTTON_DOWN | SDL_EventType::GAMEPAD_BUTTON_UP => {
                    Self::GamepadButton {
                        event_type,
                        timestamp: event.gbutton.timestamp,
                        which: event.gbutton.which,
                        button: event.gbutton.button,
                        down: event.gbutton.down,
                    }
                }
                SDL_EventType::GAMEPAD_TOUCHPAD_DOWN
                | SDL_EventType::GAMEPAD_TOUCHPAD_MOTION
                | SDL_EventType::GAMEPAD_TOUCHPAD_UP => Self::GamepadTouchpad {
                    event_type,
                    timestamp: event.gtouchpad.timestamp,
                    which: event.gtouchpad.which,
                    touchpad: event.gtouchpad.touchpad,
                    finger: event.gtouchpad.finger,
                    x: event.gtouchpad.x,
                    y: event.gtouchpad.y,
                    pressure: event.gtouchpad.pressure,
                },
                SDL_EventType::GAMEPAD_SENSOR_UPDATE => Self::GamepadSensor {
                    event_type,
                    timestamp: event.gsensor.timestamp,
                    which: event.gsensor.which,
                    sensor: event.gsensor.sensor,
                    data: event.gsensor.data,
                    sensor_timestamp: event.gsensor.sensor_timestamp,
                },
                SDL_EventType::DROP_BEGIN
                | SDL_EventType::DROP_FILE
                | SDL_EventType::DROP_TEXT
                | SDL_EventType::DROP_COMPLETE
                | SDL_EventType::DROP_POSITION => Self::Drop {
                    event_type,
                    timestamp: event.drop.timestamp,
                    window_id: event.drop.windowID,
                    x: event.drop.x,
                    y: event.drop.y,
                    source: string_from_ptr(event.drop.source),
                    data: string_from_ptr(event.drop.data),
                },
                SDL_EventType::FINGER_UP
                | SDL_EventType::FINGER_DOWN
                | SDL_EventType::FINGER_MOTION
                | SDL_EventType::FINGER_CANCELED => Self::TouchFinger {
                    event_type,
                    timestamp: event.tfinger.timestamp,
                    touch_id: event.tfinger.touchID,
                    finger_id: event.tfinger.fingerID,
                    x: event.tfinger.x,
                    y: event.tfinger.y,
                    dx: event.tfinger.dx,
                    dy: event.tfinger.dy,
                    pressure: event.tfinger.pressure,
                    window_id: event.tfinger.windowID,
                },
                SDL_EventType::PINCH_BEGIN
                | SDL_EventType::PINCH_UPDATE
                | SDL_EventType::PINCH_END => Self::PinchFinger {
                    event_type,
                    timestamp: event.pinch.timestamp,
                    scale: event.pinch.scale,
                    window_id: event.pinch.windowID,
                },
                SDL_EventType::KEYBOARD_ADDED | SDL_EventType::KEYBOARD_REMOVED => {
                    Self::KeyboardDevice {
                        event_type,
                        timestamp: event.kdevice.timestamp,
                        which: event.kdevice.which,
                    }
                }
                SDL_EventType::KEY_DOWN | SDL_EventType::KEY_UP => Self::Keyboard {
                    event_type,
                    timestamp: event.key.timestamp,
                    window_id: event.key.windowID,
                    which: event.key.which,
                    scancode: event.key.scancode,
                    key: event.key.key,
                    modifiers: event.key.r#mod,
                    raw: event.key.raw,
                    down: event.key.down,
                    repeat: event.key.repeat,
                },
                SDL_EventType::JOYSTICK_ADDED
                | SDL_EventType::JOYSTICK_REMOVED
                | SDL_EventType::JOYSTICK_UPDATE_COMPLETE => Self::JoyDevice {
                    event_type,
                    timestamp: event.jdevice.timestamp,
                    which: event.jdevice.which,
                },
                SDL_EventType::JOYSTICK_AXIS_MOTION => Self::JoyAxis {
                    event_type,
                    timestamp: event.jaxis.timestamp,
                    which: event.jaxis.which,
                    axis: event.jaxis.axis,
                    value: event.jaxis.value,
                },
                SDL_EventType::JOYSTICK_BALL_MOTION => Self::JoyBall {
                    event_type,
                    timestamp: event.jball.timestamp,
                    which: event.jball.which,
                    ball: event.jball.ball,
                    xrel: event.jball.xrel,
                    yrel: event.jball.yrel,
                },
                SDL_EventType::JOYSTICK_HAT_MOTION => Self::JoyHat {
                    event_type,
                    timestamp: event.jhat.timestamp,
                    which: event.jhat.which,
                    hat: event.jhat.hat,
                    value: event.jhat.value,
                },
                SDL_EventType::JOYSTICK_BATTERY_UPDATED => Self::JoyBattery {
                    event_type,
                    timestamp: event.jbattery.timestamp,
                    which: event.jbattery.which,
                    state: event.jbattery.state,
                    percent: event.jbattery.percent,
                },
                SDL_EventType::JOYSTICK_BUTTON_UP | SDL_EventType::JOYSTICK_BUTTON_DOWN => {
                    Self::JoyButton {
                        event_type,
                        timestamp: event.jbutton.timestamp,
                        which: event.jbutton.which,
                        button: event.jbutton.button,
                        down: event.jbutton.down,
                    }
                }
                SDL_EventType::MOUSE_ADDED | SDL_EventType::MOUSE_REMOVED => Self::MouseDevice {
                    event_type,
                    timestamp: event.mdevice.timestamp,
                    which: event.mdevice.which,
                },
                SDL_EventType::MOUSE_MOTION => Self::MouseMotion {
                    event_type,
                    timestamp: event.motion.timestamp,
                    window_id: event.motion.windowID,
                    which: event.motion.which,
                    state: event.motion.state,
                    x: event.motion.x,
                    y: event.motion.y,
                    xrel: event.motion.xrel,
                    yrel: event.motion.yrel,
                },
                SDL_EventType::MOUSE_BUTTON_DOWN | SDL_EventType::MOUSE_BUTTON_UP => {
                    Self::MouseButton {
                        event_type,
                        timestamp: event.button.timestamp,
                        window_id: event.button.windowID,
                        which: event.button.which,
                        button: event.button.button,
                        down: event.button.down,
                        clicks: event.button.clicks,
                        x: event.button.x,
                        y: event.button.y,
                    }
                }
                SDL_EventType::MOUSE_WHEEL => Self::MouseWheel {
                    event_type,
                    timestamp: event.wheel.timestamp,
                    window_id: event.wheel.windowID,
                    which: event.wheel.which,
                    x: event.wheel.x,
                    y: event.wheel.y,
                    direction: event.wheel.direction,
                    mouse_x: event.wheel.mouse_x,
                    mouse_y: event.wheel.mouse_y,
                    integer_x: event.wheel.integer_x,
                    integer_y: event.wheel.integer_y,
                },
                SDL_EventType::PEN_PROXIMITY_IN | SDL_EventType::PEN_PROXIMITY_OUT => {
                    Self::PenProximity {
                        event_type,
                        timestamp: event.pproximity.timestamp,
                        window_id: event.pproximity.windowID,
                        which: event.pproximity.which,
                        pen_state: event.pproximity.pen_state,
                        device_type: event.pproximity.device_type,
                    }
                }
                SDL_EventType::PEN_DOWN | SDL_EventType::PEN_UP => Self::PenTouch {
                    event_type,
                    timestamp: event.ptouch.timestamp,
                    window_id: event.ptouch.windowID,
                    which: event.ptouch.which,
                    pen_state: event.ptouch.pen_state,
                    x: event.ptouch.x,
                    y: event.ptouch.y,
                    eraser: event.ptouch.eraser,
                    down: event.ptouch.down,
                    device_type: event.ptouch.device_type,
                },
                SDL_EventType::PEN_MOTION => Self::PenMotion {
                    event_type,
                    timestamp: event.pmotion.timestamp,
                    window_id: event.pmotion.windowID,
                    which: event.pmotion.which,
                    pen_state: event.pmotion.pen_state,
                    x: event.pmotion.x,
                    y: event.pmotion.y,
                    device_type: event.pmotion.device_type,
                },
                SDL_EventType::PEN_BUTTON_DOWN | SDL_EventType::PEN_BUTTON_UP => Self::PenButton {
                    event_type,
                    timestamp: event.pbutton.timestamp,
                    window_id: event.pbutton.windowID,
                    which: event.pbutton.which,
                    pen_state: event.pbutton.pen_state,
                    x: event.pbutton.x,
                    y: event.pbutton.y,
                    button: event.pbutton.button,
                    down: event.pbutton.down,
                    device_type: event.pbutton.device_type,
                },
                SDL_EventType::PEN_AXIS => Self::PenAxis {
                    event_type,
                    timestamp: event.paxis.timestamp,
                    window_id: event.paxis.windowID,
                    which: event.paxis.which,
                    pen_state: event.paxis.pen_state,
                    x: event.paxis.x,
                    y: event.paxis.y,
                    axis: event.paxis.axis,
                    value: event.paxis.value,
                    device_type: event.paxis.device_type,
                },
                SDL_EventType::QUIT => Self::Quit {
                    event_type,
                    timestamp: event.quit.timestamp,
                },
                SDL_EventType::SENSOR_UPDATE => Self::Sensor {
                    event_type,
                    timestamp: event.sensor.timestamp,
                    which: event.sensor.which,
                    data: event.sensor.data,
                    sensor_timestamp: event.sensor.sensor_timestamp,
                },
                SDL_EventType::TEXT_EDITING => Self::TextEditing {
                    event_type,
                    timestamp: event.edit.timestamp,
                    window_id: event.edit.windowID,
                    text: string_from_ptr(event.edit.text),
                    start: event.edit.start,
                    length: event.edit.length,
                },
                SDL_EventType::TEXT_EDITING_CANDIDATES => Self::TextEditingCandidates {
                    event_type,
                    timestamp: event.edit_candidates.timestamp,
                    window_id: event.edit_candidates.windowID,
                    candidates: string_vec_from_const_ptr_array(
                        event.edit_candidates.candidates,
                        event.edit_candidates.num_candidates as usize,
                    ),
                    num_candidates: event.edit_candidates.num_candidates,
                    selected_candidate: event.edit_candidates.selected_candidate,
                    horizontal: event.edit_candidates.horizontal,
                },
                SDL_EventType::TEXT_INPUT => Self::TextInput {
                    event_type,
                    timestamp: event.text.timestamp,
                    window_id: event.text.windowID,
                    text: string_from_ptr(event.text.text),
                },
                SDL_EventType::USER => Self::User {
                    event_type: event.user.r#type,
                    timestamp: event.user.timestamp,
                    window_id: event.user.windowID,
                    code: event.user.code,
                    data_1: event.user.data1,
                    data_2: event.user.data2,
                },
                SDL_EventType::WINDOW_SHOWN
                | SDL_EventType::WINDOW_MOVED
                | SDL_EventType::WINDOW_HIDDEN
                | SDL_EventType::WINDOW_RESIZED
                | SDL_EventType::WINDOW_EXPOSED
                | SDL_EventType::WINDOW_RESTORED
                | SDL_EventType::WINDOW_HIT_TEST
                | SDL_EventType::WINDOW_OCCLUDED
                | SDL_EventType::WINDOW_MINIMIZED
                | SDL_EventType::WINDOW_MAXIMIZED
                | SDL_EventType::WINDOW_DESTROYED
                | SDL_EventType::WINDOW_FOCUS_LOST
                | SDL_EventType::WINDOW_MOUSE_ENTER
                | SDL_EventType::WINDOW_MOUSE_LEAVE
                | SDL_EventType::WINDOW_FOCUS_GAINED
                | SDL_EventType::WINDOW_DISPLAY_CHANGED
                | SDL_EventType::WINDOW_CLOSE_REQUESTED
                | SDL_EventType::WINDOW_ICCPROF_CHANGED
                | SDL_EventType::WINDOW_LEAVE_FULLSCREEN
                | SDL_EventType::WINDOW_ENTER_FULLSCREEN
                | SDL_EventType::WINDOW_SAFE_AREA_CHANGED
                | SDL_EventType::WINDOW_HDR_STATE_CHANGED
                | SDL_EventType::WINDOW_PIXEL_SIZE_CHANGED
                | SDL_EventType::WINDOW_METAL_VIEW_RESIZED
                | SDL_EventType::WINDOW_DISPLAY_SCALE_CHANGED => Self::Window {
                    event_type,
                    timestamp: event.window.timestamp,
                    window_id: event.window.windowID,
                    data_1: event.window.data1,
                    data_2: event.window.data2,
                },
                _ => Self::Common {
                    event_type: event.common.r#type,
                    timestamp: event.common.timestamp,
                },
            }
        }
    }
}

pub struct EventIterator {
    wait: Rc<RefCell<bool>>,
    raw_event: SDL_Event,
}

impl EventIterator {
    fn new(wait: Rc<RefCell<bool>>) -> Self {
        Self {
            wait,
            raw_event: SDL_Event::default(),
        }
    }
}

impl Iterator for EventIterator {
    type Item = Event;

    fn next(&mut self) -> Option<Self::Item> {
        unsafe {
            if !*self.wait.borrow() {
                if SDL_WaitEvent(std::ptr::from_mut(&mut self.raw_event)) {
                    Some(Event::from(self.raw_event))
                } else {
                    None
                }
            } else {
                if SDL_PollEvent(std::ptr::from_mut(&mut self.raw_event)) {
                    Some(Event::from(self.raw_event))
                } else {
                    None
                }
            }
        }
    }
}

#[derive(Clone)]
pub struct Window {
    handle: *mut SDL_Window,
    id: WindowID,
}

impl Window {
    pub fn set_title(&self, title: &str) -> SDLResult<()> {
        unsafe {
            if !SDL_SetWindowTitle(self.handle, CString::from_str(title).unwrap().as_ptr()) {
                Err(get_error())
            } else {
                Ok(())
            }
        }
    }

    pub fn set_size(&self, width: i32, height: i32) -> SDLResult<()> {
        unsafe {
            if !SDL_SetWindowSize(self.handle, width, height) {
                Err(get_error())
            } else {
                Ok(())
            }
        }
    }

    pub fn set_fullscreen_mode(&self, mode: DisplayMode) -> SDLResult<()> {
        unsafe {
            if !SDL_SetWindowFullscreenMode(self.handle, std::ptr::from_ref(&mode)) {
                Err(get_error())
            } else {
                Ok(())
            }
        }
    }

    pub fn set_fullscreen(&self, fullscreen: bool) -> SDLResult<()> {
        unsafe {
            if !SDL_SetWindowFullscreen(self.handle, fullscreen) {
                Err(get_error())
            } else {
                Ok(())
            }
        }
    }

    pub fn set_visible(&self, visible: bool) -> SDLResult<()> {
        unsafe {
            if visible {
                if !SDL_ShowWindow(self.handle) {
                    Err(get_error())
                } else {
                    Ok(())
                }
            } else {
                if !SDL_HideWindow(self.handle) {
                    Err(get_error())
                } else {
                    Ok(())
                }
            }
        }
    }

    pub fn set_relative_mouse_mode(&self, enabled: bool) -> SDLResult<()> {
        unsafe {
            if !SDL_SetWindowRelativeMouseMode(self.handle, enabled) {
                Err(get_error())
            } else {
                Ok(())
            }
        }
    }

    pub fn relative_mouse_mode_enabled(&self) -> bool {
        unsafe { SDL_GetWindowRelativeMouseMode(self.handle) }
    }

    pub fn create_surface(&self, instance: vk::Instance) -> SDLResult<vk::SurfaceKHR> {
        unsafe {
            let mut surface = vk::SurfaceKHR::default();

            if !SDL_Vulkan_CreateSurface(
                self.handle,
                instance,
                std::ptr::null(),
                std::ptr::from_mut(&mut surface),
            ) {
                Err(get_error())
            } else {
                Ok(surface)
            }
        }
    }

    pub fn id(&self) -> WindowID {
        unsafe { SDL_GetWindowID(self.handle) }
    }

    /// pixel size of the current window
    pub fn pixel_size(&self) -> SDLResult<(i32, i32)> {
        unsafe {
            let mut x = 0;
            let mut y = 0;

            if !SDL_GetWindowSizeInPixels(
                self.handle,
                std::ptr::from_mut(&mut x),
                std::ptr::from_mut(&mut y),
            ) {
                Err(get_error())
            } else {
                Ok((x, y))
            }
        }
    }
}

#[derive(Clone)]
pub struct Display {
    id: DisplayID,
}

impl Display {
    pub fn rect(&self) -> SDLResult<Rect> {
        unsafe {
            let mut rect = Rect::default();

            if !SDL_GetDisplayBounds(self.id, std::ptr::from_mut(&mut rect)) {
                Err(get_error())
            } else {
                Ok(rect)
            }
        }
    }
}

pub struct Context;

impl Context {
    pub fn new(flags: InitFlags) -> SDLResult<Self> {
        unsafe {
            if !SDL_Init(flags) {
                Err(get_error())
            } else {
                Ok(Self)
            }
        }
    }

    pub fn create_window(
        &self,
        title: &str,
        width: i32,
        height: i32,
        flags: WindowFlags,
    ) -> SDLResult<Window> {
        unsafe {
            let handle = SDL_CreateWindow(
                CString::from_str(title).unwrap().as_ptr(),
                width,
                height,
                flags,
            );
            let id = SDL_GetWindowID(handle);
            if handle.is_null() {
                Err(get_error())
            } else {
                Ok(Window { handle, id })
            }
        }
    }

    pub fn get_displays(&self) -> Vec<Display> {
        unsafe {
            let mut count = 0;
            let displays_ptr = SDL_GetDisplays(std::ptr::from_mut(&mut count));

            let displays = displays_ptr
                .cast_slice(count as usize)
                .as_ref()
                .map_or_else(Vec::new, |display_id| {
                    display_id
                        .iter()
                        .filter(|&&id| id != 0)
                        .map(|&id| Display { id })
                        .collect()
                });

            SDL_free(displays_ptr.cast::<c_void>());

            displays
        }
    }

    pub fn get_primary_display(&self) -> SDLResult<Display> {
        unsafe {
            let id = SDL_GetPrimaryDisplay();
            if id == 0 {
                Err(get_error())
            } else {
                Ok(Display { id })
            }
        }
    }

    pub fn get_ticks(&self) -> u64 {
        unsafe { SDL_GetTicks() }
    }

    pub fn events(&self, wait: Rc<RefCell<bool>>) -> EventIterator {
        EventIterator::new(wait)
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        println!("dropping SDL context");

        unsafe {
            SDL_Quit();
        }
    }
}

#[inline(always)]
fn get_error() -> String {
    unsafe { CStr::from_ptr(SDL_GetError()).to_str().unwrap().to_string() }
}

fn string_vec_from_const_ptr_array(ptr: *const *const i8, length: usize) -> Vec<String> {
    unsafe {
        ptr.cast_slice(length)
            .as_ref()
            .map_or_else(Vec::new, |slice| {
                slice
                    .iter()
                    .map(|&char_ptr| CStr::from_ptr(char_ptr).to_str().unwrap().to_string())
                    .collect()
            })
    }
}

fn string_vec_from_mut_ptr_array(ptr: *mut *const i8, length: usize) -> Vec<String> {
    unsafe {
        ptr.cast_slice(length)
            .as_ref()
            .map_or_else(Vec::new, |slice| {
                slice
                    .iter()
                    .map(|&char_ptr| CStr::from_ptr(char_ptr).to_str().unwrap().to_string())
                    .collect()
            })
    }
}

fn string_from_ptr(ptr: *const i8) -> String {
    unsafe { CStr::from_ptr(ptr).to_str().unwrap().to_string() }
}
