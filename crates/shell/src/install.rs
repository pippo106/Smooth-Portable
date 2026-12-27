// Smooth Portable, modified 2026-12-27. Manual updates, no account access.
pub fn refresh() {}
pub fn autostart()->bool {false}
pub fn claude_ready()->bool {false}
pub fn claude_setup()->Result<(),String>{Err("Unavailable in portable mode".into())}
pub fn set_autostart(_:bool)->windows::core::Result<()>{Err(windows::core::Error::from(windows::Win32::Foundation::E_NOTIMPL))}