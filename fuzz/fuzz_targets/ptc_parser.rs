#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use srx_wasm::ptc::ast::parse_program;
use srx_wasm::ptc::check::check_program;
use srx_wasm::ptc::ir::compile_checked;
use srx_wasm::ptc::lex::lex_script;

const MAX_INPUT_BYTES: usize = 8_192;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_INPUT_BYTES {
        return;
    }
    let Ok(src) = std::str::from_utf8(data) else {
        return;
    };
    let _ = lex_script(src);
    if let Ok(program) = parse_program(src)
        && let Ok(checked) = check_program(program, None, 16)
    {
        let _ = compile_checked(&checked);
    }
});
