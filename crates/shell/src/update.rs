// Smooth Portable, modified 2026-12-27. Manual updates, no account access.
use crate::jobs::Link;
use smooth_core::release::Release;
pub enum Answer { Newest(Release), Nothing, Silence }
pub fn memory_file()->std::path::PathBuf {crate::app::file("update.json")}
pub fn clean(){}
pub fn look(_: &Link){}
pub fn fetch(_: &Link,_: Release,_: bool){}