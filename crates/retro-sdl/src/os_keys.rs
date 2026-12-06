//! Things the operating system does with keys that the editor wants for
//! itself.

/// When Alt is the Atari CONTROL key, Shift with it makes the editor's
/// Shift+CONTROL chords. Windows treats Alt+Shift pressed and released on
/// their own as the "switch input language" hotkey and pops up its
/// language list. Another key pressed in between cancels that, so while
/// the two are down this sends a key that has no meaning (virtual key
/// 0xE8, unassigned, as other programs do for the same purpose). Other
/// systems: nothing.
pub fn keep_alt_shift_for_the_editor() {
    imp::send_unassigned_key();
}

#[cfg(windows)]
mod imp {
    const INPUT_KEYBOARD: u32 = 1;
    const KEYEVENTF_KEYUP: u32 = 2;
    const VK_UNASSIGNED: u16 = 0xE8;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MouseInput {
        dx: i32,
        dy: i32,
        mouse_data: u32,
        flags: u32,
        time: u32,
        extra: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        vk: u16,
        scan: u16,
        flags: u32,
        time: u32,
        extra: usize,
    }

    /// The union is as big as its biggest member (the mouse's), so the
    /// struct has the size Windows expects.
    #[repr(C)]
    #[derive(Clone, Copy)]
    union InputUnion {
        mouse: MouseInput,
        key: KeybdInput,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Input {
        kind: u32,
        u: InputUnion,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SendInput(count: u32, inputs: *const Input, size: i32) -> u32;
    }

    pub fn send_unassigned_key() {
        let key = |flags| Input {
            kind: INPUT_KEYBOARD,
            u: InputUnion {
                key: KeybdInput {
                    vk: VK_UNASSIGNED,
                    scan: 0,
                    flags,
                    time: 0,
                    extra: 0,
                },
            },
        };
        let inputs = [key(0), key(KEYEVENTF_KEYUP)];
        // SAFETY: the array holds two valid INPUT structures, and its size
        // is passed with them.
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<Input>() as i32,
            );
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn send_unassigned_key() {}
}
