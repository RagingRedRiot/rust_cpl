// Tell the linker that we’re building a Windows GUI subsystem DLL.
#![windows_subsystem = "windows"]

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_OK};

// CPL message constants.
const CPL_INIT: u32     = 1;
const CPL_GETCOUNT: u32 = 2;
const CPL_INQUIRE: u32  = 3;
const CPL_SELECT: u32   = 4;
const CPL_DBLCLK: u32   = 5;
const CPL_STOP: u32     = 6;
const CPL_EXIT: u32     = 7;

// CPLINFO structure for CPL_INQUIRE.
#[repr(C)]
pub struct CPLINFO {
    pub idIcon: i32, // Resource ID for the icon.
    pub idName: i32, // Resource ID for the name string.
    pub idInfo: i32, // Resource ID for the description string.
}

/// Convert a Rust string slice to a null-terminated wide string.
fn to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Exported entry point for the Control Panel applet.
/// This function is called by control.exe with various CPL messages.
#[no_mangle]
pub extern "system" fn CPlApplet(
    hwnd_cpl: HWND,
    u_msg: u32,
    _l_param1: LPARAM,
    l_param2: LPARAM,
) -> LRESULT {
    match u_msg {
        // Called when the applet is loaded; return nonzero to indicate success.
        CPL_INIT => {
            unsafe {
                MessageBoxW(
                    hwnd_cpl,
                    windows::core::PCWSTR(to_wide("CPL_INIT called!").as_ptr()),
                    windows::core::PCWSTR(to_wide("Debug").as_ptr()),
                    MB_OK,
                );
            }
            LRESULT(1)
        }        
        // Return the number of applets provided by this DLL. (Here, 1.)
        CPL_GETCOUNT => {
            unsafe {
                MessageBoxW(
                    hwnd_cpl,
                    windows::core::PCWSTR(to_wide("CPL_GETCOUNT called!").as_ptr()),
                    windows::core::PCWSTR(to_wide("Debug").as_ptr()),
                    MB_OK,
                );
            }
            LRESULT(1)
        },
        // Called to retrieve information about your applet.
        CPL_INQUIRE => {
            unsafe {
                MessageBoxW(
                    hwnd_cpl,
                    windows::core::PCWSTR(to_wide("CPL_INQUIRE called!").as_ptr()),
                    windows::core::PCWSTR(to_wide("Debug").as_ptr()),
                    MB_OK,
                );
            }
            unsafe {
                let cplinfo_ptr = l_param2.0 as *mut CPLINFO;
                if !cplinfo_ptr.is_null() {
                    (*cplinfo_ptr).idIcon = 101; // (Your icon resource ID)
                    (*cplinfo_ptr).idName = 102; // (Your name resource ID)
                    (*cplinfo_ptr).idInfo = 103; // (Your description resource ID)
                }
            }
            LRESULT(0)
        }
        // Called when the user double-clicks the applet.
        CPL_DBLCLK => {
            unsafe {
                MessageBoxW(
                    hwnd_cpl,
                    windows::core::PCWSTR(to_wide("CPL_DBLCLK called!").as_ptr()),
                    windows::core::PCWSTR(to_wide("Debug").as_ptr()),
                    MB_OK,
                );
            }
            LRESULT(1)
        }
        // CPL_STOP and CPL_EXIT are sent when the Control Panel is closing.
        CPL_STOP => {
            unsafe {
                MessageBoxW(
                    hwnd_cpl,
                    windows::core::PCWSTR(to_wide("CPL_STOP called!").as_ptr()),
                    windows::core::PCWSTR(to_wide("Debug").as_ptr()),
                    MB_OK,
                );
            }
            LRESULT(0)
        },
        CPL_EXIT => {
            unsafe {
                MessageBoxW(
                    hwnd_cpl,
                    windows::core::PCWSTR(to_wide("CPL_EXIT called!").as_ptr()),
                    windows::core::PCWSTR(to_wide("Debug").as_ptr()),
                    MB_OK,
                );
            }
            LRESULT(0)
        },
        // Ignore any other messages.
        _ => LRESULT(0),
    }
}
