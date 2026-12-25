//! Windows `.cmd`, `.bat`, and `cmd.exe` argument validation (CVE-2024-24576).

use crate::PtySysError;

/// Rejects arguments containing CVE-2024-24576 shell metacharacters or control chars for batch programs.
pub fn validate_windows_batch_args(program: &str, args: &[String]) -> Result<(), PtySysError> {
    if program.is_empty()
        || program
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
    {
        return Err(PtySysError::UnsafeBatchArgument(program.to_owned()));
    }
    let trimmed = program
        .trim()
        .trim_matches('"')
        .trim_end_matches([' ', '.'])
        .to_ascii_lowercase();
    let after_drive = if trimmed.len() >= 2
        && trimmed.as_bytes()[0].is_ascii_alphabetic()
        && trimmed.as_bytes()[1] == b':'
    {
        2
    } else {
        0
    };
    let no_ads = match trimmed[after_drive..].find(':') {
        Some(idx) => trimmed[..after_drive + idx].trim_end_matches([' ', '.']),
        None => trimmed.as_str(),
    };
    let basename = no_ads.rsplit(['\\', '/']).next().unwrap_or(no_ads);
    let is_batch = no_ads.ends_with(".cmd")
        || no_ads.ends_with(".bat")
        || no_ads.ends_with(".btm")
        || basename == "cmd"
        || basename == "cmd.exe"
        || basename == "command.com";
    if !is_batch {
        return Ok(());
    }
    for arg in args {
        if arg
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
            || arg.contains(['"', '%', '&', '|', '<', '>', '^', '!', '(', ')', ';', '`'])
        {
            return Err(PtySysError::UnsafeBatchArgument(arg.clone()));
        }
    }
    Ok(())
}
