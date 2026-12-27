//! Optional libretro microphone interface v1.
use super::{c_void, Machine, RetroEnvironmentT};
const GET_MICROPHONE_INTERFACE: u32 = 0x10000 | 75;
type Handle = *mut c_void;

#[repr(C)]
#[derive(Default)]
struct Interface {
    version: u32,
    open: Option<unsafe extern "C" fn(*const u32) -> Handle>,
    close: Option<unsafe extern "C" fn(Handle)>,
    params: Option<unsafe extern "C" fn(Handle, *mut u32) -> bool>,
    enable: Option<unsafe extern "C" fn(Handle, bool) -> bool>,
    enabled: Option<unsafe extern "C" fn(Handle) -> bool>,
    read: Option<unsafe extern "C" fn(Handle, *mut i16, usize) -> i32>,
}

pub struct Input {
    interface: Interface,
    handle: Handle,
    rate: u32,
    samples: Vec<i16>,
}

impl Input {
    pub unsafe fn open(cb: RetroEnvironmentT) -> Option<Self> {
        let mut interface = Interface {
            version: 1,
            ..Default::default()
        };
        if !cb?(
            GET_MICROPHONE_INTERFACE,
            (&mut interface as *mut Interface).cast(),
        ) || interface.version != 1
        {
            return None;
        }
        let enable = interface.enable?;
        interface.close?;
        interface.read?;
        let mut rate = 24000;
        let handle = interface.open?(&rate);
        if handle.is_null() {
            return None;
        }
        let mut input = Self {
            interface,
            handle,
            rate,
            samples: Vec::new(),
        };
        if !enable(handle, true) {
            return None;
        }
        if let Some(params) = input.interface.params {
            if !params(handle, &mut rate) || !(1000..=192000).contains(&rate) {
                return None;
            }
        }
        input.rate = rate;
        input.samples.resize((rate / 60) as usize, 0);
        Some(input)
    }

    pub fn poll(&mut self, machine: &mut Machine) {
        // The handle lives from open until Drop on the libretro thread.
        let n = unsafe {
            self.interface.read.unwrap()(self.handle, self.samples.as_mut_ptr(), self.samples.len())
        };
        if let Some(samples) = self.samples.get(..n as usize) {
            machine.push_microphone(samples, self.rate);
        }
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        unsafe {
            self.interface.close.unwrap()(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn frontend_capture_uses_negotiated_rate_and_closes_on_unload() {
        static CLOSED: AtomicBool = AtomicBool::new(false);
        unsafe extern "C" fn env(command: u32, data: *mut c_void) -> bool {
            if command != GET_MICROPHONE_INTERFACE {
                return false;
            }
            let api = &mut *data.cast::<Interface>();
            api.open = Some(open);
            api.close = Some(close);
            api.enable = Some(enable);
            api.params = Some(params);
            api.read = Some(read);
            true
        }
        unsafe extern "C" fn open(_: *const u32) -> Handle {
            std::ptr::dangling_mut::<u8>().cast()
        }
        unsafe extern "C" fn close(_: Handle) {
            CLOSED.store(true, Ordering::Relaxed);
        }
        unsafe extern "C" fn enable(_: Handle, state: bool) -> bool {
            state
        }
        unsafe extern "C" fn params(_: Handle, rate: *mut u32) -> bool {
            *rate = 48000;
            true
        }
        unsafe extern "C" fn read(_: Handle, data: *mut i16, len: usize) -> i32 {
            std::slice::from_raw_parts_mut(data, len).fill(1234);
            len as i32
        }
        assert!(unsafe { Input::open(None) }.is_none());
        let mut input = unsafe { Input::open(Some(env)) }.unwrap();
        input.poll(&mut Machine::new_emulator(&bbkemu_core::model::MODEL_4980));
        assert_eq!(input.samples, vec![1234; 800]);
        drop(input);
        assert!(CLOSED.load(Ordering::Relaxed));
    }
}
