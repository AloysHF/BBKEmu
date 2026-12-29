//! Device shell presentation management for the libretro core.
//!
//! Encapsulates the code-drawn product shell, the core option that enables it,
//! the L3 toggle, and geometry updates sent to the frontend.

use std::ffi::CStr;
use std::ptr;

use bbkemu_core::lcd::{Frame, Geometry};
use bbkemu_core::model::BbkModel;
use bbkemu_ui::{DeviceSkin, DEFAULT_DEVICE_SCALE, MAX_DEVICE_SIZE};

use crate::{
    RetroGameGeometry, RetroInputStateT, RetroVariable, ENVIRONMENT_CB, RETRO_DEVICE_JOYPAD,
    RETRO_ENVIRONMENT_GET_VARIABLE, RETRO_ENVIRONMENT_SET_GEOMETRY,
};

const RETRO_DEVICE_ID_JOYPAD_L3: u32 = 14;
const RETRO_DEVICE_POINTER: u32 = 6;
const POINTER_X: u32 = 0;
const POINTER_Y: u32 = 1;
const POINTER_PRESSED: u32 = 2;
const MAX_TOUCH_POINTS: u32 = 16;

/// Core option descriptor: registered in `retro_set_environment`.
pub(super) const DEVICE_SHELL_OPTION: (&str, &str) = (
    "bbkemu_device_shell",
    "Device Shell (Full Keyboard); enabled|disabled",
);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ShellMode {
    #[default]
    Full,
    LcdOnly,
}

impl ShellMode {
    fn toggled(self) -> Self {
        match self {
            Self::Full => Self::LcdOnly,
            Self::LcdOnly => Self::Full,
        }
    }
}

/// Geometry reported before a shell exists, sized for the widest model.
pub(super) fn fallback_geometry() -> RetroGameGeometry {
    RetroGameGeometry {
        base_width: MAX_DEVICE_SIZE.0 as u32,
        base_height: MAX_DEVICE_SIZE.1 as u32,
        max_width: MAX_DEVICE_SIZE.0 as u32,
        max_height: MAX_DEVICE_SIZE.1 as u32,
        aspect_ratio: 0.0,
    }
}

fn shell_mode_for(value: Option<&CStr>) -> ShellMode {
    match value {
        Some(value) if value == c"disabled" => ShellMode::LcdOnly,
        _ => ShellMode::Full,
    }
}

unsafe fn selected_shell_mode() -> ShellMode {
    let key = std::ffi::CString::new(DEVICE_SHELL_OPTION.0).expect("core option key has no NUL");
    let mut variable = RetroVariable {
        key: key.as_ptr(),
        value: ptr::null(),
    };
    let value = if ENVIRONMENT_CB.is_some_and(|cb| {
        cb(
            RETRO_ENVIRONMENT_GET_VARIABLE,
            (&mut variable as *mut RetroVariable).cast(),
        )
    }) && !variable.value.is_null()
    {
        Some(CStr::from_ptr(variable.value))
    } else {
        None
    };
    shell_mode_for(value)
}

/// Owns the skin and the composited frame, and tracks device-shell changes.
pub(super) struct Presentation {
    skin: DeviceSkin,
    /// Panel geometry of the model the skin was drawn for; LCD-only mode sizes
    /// its buffer from this instead of assuming the A-series panel.
    panel: Geometry,
    frame: Vec<u32>,
    shell_mode: ShellMode,
    configured_shell_mode: ShellMode,
    toggle_down: bool,
    wait_for_release: bool,
}

impl Presentation {
    pub(super) fn new(model: &'static BbkModel) -> anyhow::Result<Self> {
        let shell_mode = unsafe { selected_shell_mode() };
        Ok(Self::with_skin(
            DeviceSkin::code(model, DEFAULT_DEVICE_SCALE)?,
            shell_mode,
        ))
    }

    /// Rebuild the shell when the frontend switched to another model. Returns
    /// true when the skin changed, so the caller can resend the geometry.
    pub(super) fn sync_model(&mut self, model: &'static BbkModel) -> bool {
        if self.skin.model_id() == model.id {
            return false;
        }
        match DeviceSkin::code(model, DEFAULT_DEVICE_SCALE) {
            Ok(skin) => {
                self.panel = skin.panel();
                self.skin = skin;
                true
            }
            Err(error) => {
                log::error!("BBKEmu: cannot draw the {} shell: {error}", model.id);
                false
            }
        }
    }

    fn size_for(&self, shell_mode: ShellMode) -> (usize, usize) {
        match shell_mode {
            ShellMode::Full => (self.skin.width(), self.skin.height()),
            ShellMode::LcdOnly => (self.panel.width, self.panel.height),
        }
    }

    fn geometry_for(&self, shell_mode: ShellMode) -> RetroGameGeometry {
        let (width, height) = self.size_for(shell_mode);
        RetroGameGeometry {
            base_width: width as u32,
            base_height: height as u32,
            max_width: MAX_DEVICE_SIZE.0 as u32,
            max_height: MAX_DEVICE_SIZE.1 as u32,
            aspect_ratio: 0.0,
        }
    }

    fn with_skin(skin: DeviceSkin, shell_mode: ShellMode) -> Self {
        Self {
            panel: skin.panel(),
            skin,
            frame: Vec::new(),
            shell_mode,
            configured_shell_mode: shell_mode,
            toggle_down: false,
            wait_for_release: false,
        }
    }

    /// Map a frontend pointer coordinate to native LCD coordinates.
    pub(super) fn panel_point(&self, x: i16, y: i16) -> Option<(usize, usize)> {
        let (w, h) = self.size_for(self.shell_mode);
        let x = pointer_pixel(x, w)?;
        let y = pointer_pixel(y, h)?;
        match self.shell_mode {
            ShellMode::Full => self.skin.panel_point(x, y),
            ShellMode::LcdOnly => Some((x, y)),
        }
    }

    pub(super) fn panel_key(&self, x: i16, y: i16) -> Option<u8> {
        if self.shell_mode != ShellMode::Full {
            return None;
        }
        let (w, h) = self.size_for(self.shell_mode);
        self.skin
            .hit_test_code(pointer_pixel(x, w)?, pointer_pixel(y, h)?)
    }

    /// Resolve a pointer position to a cell on the
    /// electromagnetic point board, when the full shell is shown.
    pub(super) fn point_board(&self, x: i16, y: i16) -> Option<(u32, u32)> {
        if self.shell_mode != ShellMode::Full {
            return None;
        }
        let (w, h) = self.size_for(self.shell_mode);
        let point = (pointer_pixel(x, w)?, pointer_pixel(y, h)?);
        self.skin.point_board(point.0, point.1)
    }

    pub(super) fn geometry(&self) -> RetroGameGeometry {
        self.geometry_for(self.shell_mode)
    }

    /// Poll L3 and core-option updates. Returns true when L3 is currently
    /// held, so the caller can avoid treating it as a regular joypad key.
    pub(super) unsafe fn poll(&mut self, get_state: RetroInputStateT) -> bool {
        let toggle_down = get_state
            .is_some_and(|read| read(0, RETRO_DEVICE_JOYPAD, 0, RETRO_DEVICE_ID_JOYPAD_L3) != 0);
        let mut next_mode = self.shell_mode;
        if toggle_down && !self.toggle_down && !self.wait_for_release {
            next_mode = self.shell_mode.toggled();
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
            let configured = selected_shell_mode();
            if configured != self.configured_shell_mode {
                self.configured_shell_mode = configured;
                next_mode = configured;
            }
        }

        if next_mode != self.shell_mode {
            let mut geometry = self.geometry_for(next_mode);
            if ENVIRONMENT_CB.is_some_and(|cb| {
                cb(
                    RETRO_ENVIRONMENT_SET_GEOMETRY,
                    (&mut geometry as *mut RetroGameGeometry).cast(),
                )
            }) {
                self.shell_mode = next_mode;
                self.wait_for_release = true;
            }
        }
        if self.wait_for_release && !toggle_down {
            self.wait_for_release = false;
        }
        toggle_down
    }

    /// Translate a frontend pointer press on the drawn device shell into a
    /// physical key. Only the full-shell view has clickable keyboard regions.
    pub(super) unsafe fn poll_pointer(&self, get_state: RetroInputStateT) -> Option<u8> {
        if self.shell_mode != ShellMode::Full {
            return None;
        }
        let read = get_state?;
        (0..MAX_TOUCH_POINTS)
            .take_while(|&index| read(0, RETRO_DEVICE_POINTER, index, POINTER_PRESSED) != 0)
            .find_map(|index| {
                self.panel_key(
                    read(0, RETRO_DEVICE_POINTER, index, POINTER_X),
                    read(0, RETRO_DEVICE_POINTER, index, POINTER_Y),
                )
            })
    }

    /// Composite the device shell with the live panel frame.
    ///
    /// `pressed` is a device key code: the `BbkKey` discriminant on the
    /// A-series, the key-matrix position on the 7980.
    pub(super) fn render(&mut self, lcd: &Frame, pressed: Option<u8>) -> (&[u32], usize, usize) {
        let (width, height) = self.size_for(self.shell_mode);
        if self.shell_mode == ShellMode::Full {
            self.skin.render_into_code(lcd, pressed, &mut self.frame);
        } else {
            // Keep a valid frame for frontends that reuse the last buffer.
            self.frame.clear();
            self.frame.resize(width * height, self.skin.lcd_shades()[0]);
            if lcd.geometry().is_color() {
                // A direct-colour panel carries its colour per pixel, so there
                // is no palette to look a shade up in.
                for y in 0..height {
                    for x in 0..width {
                        self.frame[y * width + x] =
                            bbkemu_ui::rgb565_to_rgb(lcd.rgb(x, y).unwrap_or(0));
                    }
                }
            } else {
                let shades = self.skin.lcd_shades();
                for y in 0..height {
                    for x in 0..width {
                        let shade = lcd.shade(x, y) as usize;
                        self.frame[y * width + x] = shades[shade.min(shades.len() - 1)];
                    }
                }
            }
        }
        (&self.frame, width, height)
    }
}

pub(super) fn pointer_pixel(coordinate: i16, size: usize) -> Option<usize> {
    let coordinate = i32::from(coordinate) + i32::from(i16::MAX);
    let range = 2 * i16::MAX as usize;
    (coordinate >= 0).then(|| coordinate as usize * (size - 1) / range)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bbkemu_core::model::{MODEL_4980, MODEL_4988, MODEL_7980};
    use bbkemu_ui::panel_geometry;

    #[test]
    fn device_shell_option_defaults_to_full_and_only_accepts_disabled_as_lcd_only() {
        assert_eq!(shell_mode_for(None), ShellMode::Full);
        assert_eq!(shell_mode_for(Some(c"enabled")), ShellMode::Full);
        assert_eq!(shell_mode_for(Some(c"disabled")), ShellMode::LcdOnly);
        assert_eq!(shell_mode_for(Some(c"other")), ShellMode::Full);
    }

    #[test]
    fn pointread_keys_only_hit_in_full_shell() {
        use bbkemu_core::model::{MODEL_T800, MODEL_T900};
        for (model, x, y, w, h, code) in [
            (&MODEL_T800, 1477, 285, 1537, 962, 0),
            (&MODEL_T900, 1337, 841, 1551, 945, 10),
        ] {
            let skin = DeviceSkin::code(model, DEFAULT_DEVICE_SCALE).unwrap();
            let mut p = Presentation::with_skin(skin, ShellMode::Full);
            let (x, y) = (
                (x * 65534 / w - 32767) as i16,
                (y * 65534 / h - 32767) as i16,
            );
            assert_eq!(p.panel_key(x, y), Some(code), "{}", model.id);
            p.shell_mode = ShellMode::LcdOnly;
            assert_eq!(p.panel_key(x, y), None);
        }
    }

    #[test]
    fn mode_geometry_matches_rendered_frame() {
        let skin = DeviceSkin::code(&MODEL_4980, DEFAULT_DEVICE_SCALE).expect("skin must render");
        let mut presentation = Presentation::with_skin(skin, ShellMode::Full);
        let lcd = Frame::blank(panel_geometry(&MODEL_4980));
        for mode in [ShellMode::Full, ShellMode::LcdOnly] {
            presentation.shell_mode = mode;
            let geometry = presentation.geometry();
            let (frame, width, height) = presentation.render(&lcd, None);
            assert_eq!(
                (width, height),
                (geometry.base_width as usize, geometry.base_height as usize)
            );
            assert_eq!(frame.len(), width * height);
        }
    }

    /// Each model's LCD-only view is its own panel, and the 7980's four shades
    /// survive into the composited buffer.
    #[test]
    fn lcd_mode_uses_the_panel_of_the_loaded_model() {
        for model in [&MODEL_4980, &MODEL_4988, &MODEL_7980] {
            let skin = DeviceSkin::code(model, DEFAULT_DEVICE_SCALE).expect("skin must render");
            let mut presentation = Presentation::with_skin(skin, ShellMode::LcdOnly);
            let geometry = panel_geometry(model);
            let deepest = Frame::new(geometry, vec![geometry.levels - 1; geometry.pixels()]);
            let (frame, width, height) = presentation.render(&deepest, None);
            assert_eq!((width, height), (geometry.width, geometry.height));
            assert_eq!(
                frame[0],
                model.panel_shades[usize::from(geometry.levels) - 1]
            );
        }
    }

    /// A direct-colour panel carries no shades: its RGB565 pixels have to
    /// reach the frontend intact instead of being looked up in a palette.
    #[test]
    fn lcd_mode_expands_a_colour_panel() {
        use bbkemu_core::model::MODEL_9588;

        let skin = DeviceSkin::code(&MODEL_9588, DEFAULT_DEVICE_SCALE).expect("skin must render");
        let mut presentation = Presentation::with_skin(skin, ShellMode::LcdOnly);
        let geometry = panel_geometry(&MODEL_9588);
        let mut pixels = vec![0u8; geometry.bytes()];
        pixels[0..2].copy_from_slice(&0xF800u16.to_le_bytes()); // pure red
        pixels[2..4].copy_from_slice(&0x001Fu16.to_le_bytes()); // pure blue
        let frame = Frame::new(geometry, pixels);

        let (rendered, width, height) = presentation.render(&frame, None);
        assert_eq!((width, height), (240, 320));
        assert_eq!(rendered[0], 0x00FF_0000);
        assert_eq!(rendered[1], 0x0000_00FF);
    }

    /// The 9388 shares the JZ47x0 colour panel, and its shell is drawn in its
    /// own source space (1060 wide at scale 1) rather than the 9588's.
    #[test]
    fn the_9388_shell_and_panel_are_reachable_from_a_model() {
        use bbkemu_core::model::MODEL_9388;

        let skin = DeviceSkin::code(&MODEL_9388, DEFAULT_DEVICE_SCALE).expect("skin must render");
        assert_eq!(skin.model_id(), "9388");
        assert!(skin.panel().is_color());
        assert_eq!((skin.panel().width, skin.panel().height), (240, 320));

        let geometry = panel_geometry(&MODEL_9388);
        assert_eq!((geometry.width, geometry.height), (240, 320));
    }

    #[test]
    fn geometry_max_holds_every_shell() {
        let geometry = fallback_geometry();
        assert_eq!(geometry.max_width as usize, MAX_DEVICE_SIZE.0);
        assert_eq!(geometry.max_height as usize, MAX_DEVICE_SIZE.1);
        for model in [&MODEL_4980, &MODEL_4988, &MODEL_7980] {
            let skin = DeviceSkin::code(model, DEFAULT_DEVICE_SCALE).expect("skin must render");
            let mut presentation = Presentation::with_skin(skin, ShellMode::Full);
            let device = presentation.geometry();
            assert!(device.base_width as usize <= geometry.max_width as usize);
            assert!(device.base_height as usize <= geometry.max_height as usize);
            // Switching models re-cuts the shell and the panel, so the geometry
            // follows both.
            let other = if model.id == "4980" {
                &MODEL_7980
            } else {
                &MODEL_4980
            };
            assert!(presentation.sync_model(other));
            assert!(!presentation.sync_model(other));
            let (width, height) = presentation.size_for(ShellMode::Full);
            let swapped = presentation.geometry();
            assert_eq!(
                (swapped.base_width, swapped.base_height),
                (width as u32, height as u32)
            );
            assert_eq!(presentation.skin.model_id(), other.id);
            assert_eq!(presentation.panel, panel_geometry(other));
        }
    }

    #[test]
    fn pointer_pixel_maps_the_full_frame_and_rejects_the_offscreen_sentinel() {
        assert_eq!(pointer_pixel(i16::MIN, 513), None);
        assert_eq!(pointer_pixel(-i16::MAX, 513), Some(0));
        assert_eq!(pointer_pixel(i16::MAX, 513), Some(512));
        assert_eq!(pointer_pixel(0, 600), Some(299));
    }

    #[test]
    fn pointer_press_hits_every_model_shell_keyboard() {
        use std::sync::atomic::{AtomicI16, Ordering};

        static PX: AtomicI16 = AtomicI16::new(0);
        static PY: AtomicI16 = AtomicI16::new(0);

        unsafe extern "C" fn pressed(_port: u32, _device: u32, _index: u32, id: u32) -> i16 {
            match id {
                POINTER_X => PX.load(Ordering::SeqCst),
                POINTER_Y => PY.load(Ordering::SeqCst),
                POINTER_PRESSED => 1,
                _ => 0,
            }
        }

        unsafe extern "C" fn released(_port: u32, _device: u32, _index: u32, _id: u32) -> i16 {
            0
        }

        use bbkemu_core::model::{
            MODEL_4980, MODEL_4988, MODEL_5980, MODEL_7980, MODEL_9188, MODEL_9288, MODEL_9288S,
            MODEL_9288T, MODEL_9388, MODEL_9588, MODEL_9688, MODEL_A100, MODEL_T800, MODEL_T900,
        };
        let models = [
            &MODEL_4980,
            &MODEL_4988,
            &MODEL_5980,
            &MODEL_7980,
            &MODEL_9188,
            &MODEL_9288,
            &MODEL_9288S,
            &MODEL_9288T,
            &MODEL_9388,
            &MODEL_9588,
            &MODEL_9688,
            &MODEL_A100,
            &MODEL_T800,
            &MODEL_T900,
        ];
        for model in models {
            let skin = DeviceSkin::code(model, DEFAULT_DEVICE_SCALE)
                .unwrap_or_else(|error| panic!("{} shell must render: {error}", model.id));
            let (width, height) = (skin.width(), skin.height());
            let mut target = None;
            'search: for y in 1..height - 1 {
                for x in 1..width - 1 {
                    let Some(code) = skin.hit_test_code(x, y) else {
                        continue;
                    };
                    // Pick an interior pixel so pointer-coordinate rounding
                    // cannot land outside the key region.
                    let interior = skin.hit_test_code(x - 1, y) == Some(code)
                        && skin.hit_test_code(x + 1, y) == Some(code)
                        && skin.hit_test_code(x, y - 1) == Some(code)
                        && skin.hit_test_code(x, y + 1) == Some(code);
                    if interior {
                        let coord = |p: usize, size: usize| {
                            (p as i32 * (2 * i16::MAX as i32) / (size - 1) as i32 - i16::MAX as i32)
                                as i16
                        };
                        target = Some((coord(x, width), coord(y, height), code));
                        break 'search;
                    }
                }
            }
            let (px, py, expected) =
                target.unwrap_or_else(|| panic!("{} shell must have clickable keys", model.id));
            PX.store(px, Ordering::SeqCst);
            PY.store(py, Ordering::SeqCst);
            let presentation = Presentation::with_skin(skin, ShellMode::Full);
            assert_eq!(
                unsafe { presentation.poll_pointer(Some(released)) },
                None,
                "{} released pointer",
                model.id
            );
            assert_eq!(
                unsafe { presentation.poll_pointer(Some(pressed)) },
                Some(expected),
                "{} pressed pointer",
                model.id
            );

            let lcd_only = Presentation::with_skin(
                DeviceSkin::code(model, DEFAULT_DEVICE_SCALE)
                    .unwrap_or_else(|error| panic!("{} shell must render: {error}", model.id)),
                ShellMode::LcdOnly,
            );
            assert_eq!(
                unsafe { lcd_only.poll_pointer(Some(pressed)) },
                None,
                "{} LCD-only mode has no clickable shell",
                model.id
            );
        }
    }
}
