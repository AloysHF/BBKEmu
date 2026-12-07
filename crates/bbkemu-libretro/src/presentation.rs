//! Device/LCD display mode management for the libretro core.
//!
//! Encapsulates the code-drawn A4980 shell, the core option that selects the
//! display mode, the L3 toggle, and geometry updates sent to the frontend.

use std::ffi::CStr;
use std::ptr;

use bbkemu_core::input::BbkKey;
use bbkemu_core::lcd::{LCD_HEIGHT, LCD_WIDTH};
use bbkemu_ui::{DeviceSkin, DEFAULT_DEVICE_SIZE};

use crate::{
    RetroGameGeometry, RetroInputStateT, RetroVariable, ENVIRONMENT_CB, RETRO_DEVICE_JOYPAD,
    RETRO_ENVIRONMENT_GET_VARIABLE, RETRO_ENVIRONMENT_SET_GEOMETRY,
};

const RETRO_DEVICE_ID_JOYPAD_L3: u32 = 14;

/// Core option descriptor: registered in `retro_set_environment`.
pub(super) const DISPLAY_OPTION: (&str, &str) = ("bbkemu_display", "Display Mode; device|lcd");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum DisplayMode {
    #[default]
    Device,
    Lcd,
}

impl DisplayMode {
    fn size(self) -> (usize, usize) {
        match self {
            Self::Device => DEFAULT_DEVICE_SIZE,
            Self::Lcd => (LCD_WIDTH, LCD_HEIGHT),
        }
    }

    pub(super) fn geometry(self) -> RetroGameGeometry {
        let (width, height) = self.size();
        RetroGameGeometry {
            base_width: width as u32,
            base_height: height as u32,
            max_width: DEFAULT_DEVICE_SIZE.0 as u32,
            max_height: DEFAULT_DEVICE_SIZE.1 as u32,
            aspect_ratio: 0.0,
        }
    }

    fn toggled(self) -> Self {
        match self {
            Self::Device => Self::Lcd,
            Self::Lcd => Self::Device,
        }
    }
}

unsafe fn selected_mode() -> DisplayMode {
    let key = std::ffi::CString::new(DISPLAY_OPTION.0).expect("core option key has no NUL");
    let mut variable = RetroVariable {
        key: key.as_ptr(),
        value: ptr::null(),
    };
    if ENVIRONMENT_CB.is_some_and(|cb| {
        cb(
            RETRO_ENVIRONMENT_GET_VARIABLE,
            (&mut variable as *mut RetroVariable).cast(),
        )
    }) && !variable.value.is_null()
        && CStr::from_ptr(variable.value) == c"lcd"
    {
        DisplayMode::Lcd
    } else {
        DisplayMode::Device
    }
}

/// Owns the skin and the composited frame, and tracks display-mode changes.
pub(super) struct Presentation {
    skin: DeviceSkin,
    frame: Vec<u32>,
    mode: DisplayMode,
    configured_mode: DisplayMode,
    toggle_down: bool,
    wait_for_release: bool,
}

impl Presentation {
    pub(super) fn new() -> anyhow::Result<Self> {
        let mode = unsafe { selected_mode() };
        Ok(Self::with_skin(
            DeviceSkin::code(bbkemu_ui::DEFAULT_DEVICE_SCALE)?,
            mode,
        ))
    }

    fn with_skin(skin: DeviceSkin, mode: DisplayMode) -> Self {
        Self {
            skin,
            frame: Vec::new(),
            mode,
            configured_mode: mode,
            toggle_down: false,
            wait_for_release: false,
        }
    }

    pub(super) fn geometry(&self) -> RetroGameGeometry {
        self.mode.geometry()
    }

    /// Poll L3 and core-option updates. Returns true when L3 is currently
    /// held, so the caller can avoid treating it as a regular joypad key.
    pub(super) unsafe fn poll(&mut self, get_state: RetroInputStateT) -> bool {
        let toggle_down = get_state
            .is_some_and(|read| read(0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_L3) != 0);
        let mut next_mode = self.mode;
        if toggle_down && !self.toggle_down && !self.wait_for_release {
            next_mode = self.mode.toggled();
        }
        self.toggle_down = toggle_down;

        let mut updated = false;
        let cb = ENVIRONMENT_CB;
        if cb.is_some_and(|cb| {
            cb(
                crate::RETRO_ENVIRONMENT_GET_VARIABLE_UPDATE,
                (&mut updated as *mut bool).cast(),
            )
        }) && updated
        {
            let configured = selected_mode();
            if configured != self.configured_mode {
                self.configured_mode = configured;
                next_mode = configured;
            }
        }

        if next_mode != self.mode {
            let mut geometry = next_mode.geometry();
            if ENVIRONMENT_CB.is_some_and(|cb| {
                cb(
                    RETRO_ENVIRONMENT_SET_GEOMETRY,
                    (&mut geometry as *mut RetroGameGeometry).cast(),
                )
            }) {
                self.mode = next_mode;
                self.wait_for_release = true;
            }
        }
        if self.wait_for_release && !toggle_down {
            self.wait_for_release = false;
        }
        toggle_down
    }

    /// Composite the device shell with the live LCD framebuffer.
    pub(super) fn render(
        &mut self,
        lcd: &[bool; LCD_WIDTH * LCD_HEIGHT],
        pressed: Option<BbkKey>,
    ) -> (&[u32], usize, usize) {
        let (width, height) = self.mode.size();
        if self.mode == DisplayMode::Device {
            self.skin.render_into(lcd, pressed, &mut self.frame);
        } else {
            // Keep a valid frame for frontends that reuse the last buffer.
            self.frame.clear();
            self.frame.resize(width * height, 0x00A8_B8A0);
            for y in 0..LCD_HEIGHT {
                for x in 0..LCD_WIDTH {
                    let color = if lcd[y * LCD_WIDTH + x] {
                        0x0014_1814
                    } else {
                        0x00A8_B8A0
                    };
                    self.frame[y * width + x] = color;
                }
            }
        }
        (&self.frame, width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_geometry_matches_rendered_frame() {
        let skin = DeviceSkin::code(bbkemu_ui::DEFAULT_DEVICE_SCALE).expect("skin must render");
        let mut presentation = Presentation::with_skin(skin, DisplayMode::Device);
        let lcd = [false; LCD_WIDTH * LCD_HEIGHT];
        for mode in [DisplayMode::Device, DisplayMode::Lcd] {
            presentation.mode = mode;
            let geometry = presentation.geometry();
            let (frame, width, height) = presentation.render(&lcd, None);
            assert_eq!(
                (width, height),
                (geometry.base_width as usize, geometry.base_height as usize)
            );
            assert_eq!(frame.len(), width * height);
        }
    }

    #[test]
    fn geometry_max_can_hold_the_device_shell() {
        let geometry = DisplayMode::Lcd.geometry();
        assert_eq!(geometry.max_width as usize, DEFAULT_DEVICE_SIZE.0);
        assert_eq!(geometry.max_height as usize, DEFAULT_DEVICE_SIZE.1);
    }
}
