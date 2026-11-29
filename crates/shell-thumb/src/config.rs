//! What differs between the apps: the handler's class id, the command line tool that draws a
//! file, and how it is asked to.

use windows::core::GUID;

/// The handler's class id; the installer registers the same one.
pub const CLSID: GUID = GUID::from_u128(0x8249a152024e571dbf79c6351d799660);
/// Installed beside the handler's DLL.
pub const TOOL: &str = "wordcraft-cli.exe";

/// The tool's arguments to draw the first page, slide or sheet of `input` into the PNG `output`.
pub fn arguments(input: &str, output: &str, size: u32) -> Vec<String> {
    let _ = size;
    vec!["render".into(), input.into(), output.into(), "--page".into(), "1".into(), "--scale".into(), "1".into()]
}
