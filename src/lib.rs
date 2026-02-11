use term_size::dimensions;
pub mod install;
pub mod query;

pub fn custom_format(bar_size: usize) -> String {
    // format!(
    //     "[{{elapsed_precise}}{{spinner}}] [{{bar:{bar_size}.red/black}}] {{pos:>7.red}}/{{len:7}} {{msg}}",
    //     bar_size = bar_size
    // )
    format!(
        "[{{bar:{bar_size}.red/black}}] {{pos:>7.red}}/{{len:7}}\n {{msg}}",
        bar_size = bar_size
    )
}

pub fn custom_dl_format(bar_size: usize) -> String {
    // format!(
    //     "{{msg}}\n[{{elapsed_precise}}{{spinner}}] [{{bar:{bar_size}.red/black}}] {{bytes}}/{{total_bytes}} ({{bytes_per_sec}}, {{eta}})",
    //     bar_size = bar_size
    // )
    format!(
        "[{{bar:{bar_size}.red/black}}] {{bytes}}/{{total_bytes}} {{bytes_per_sec}} {{eta}}\n {{msg}})",
        bar_size = bar_size
    )
}
pub fn term_size() -> usize {
    dimensions().unwrap_or((45, 0)).0
}
