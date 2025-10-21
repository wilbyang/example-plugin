#[allow(warnings)]
mod bindings;

use bindings::Guest;

struct Component;

impl Guest for Component {
    fn name() -> String {
        "example-plugin".to_string()
    }

    fn run(input: String) -> String {
        format!("plugin processexxd: {}", input)
    }
}

bindings::export!(Component with_types_in bindings);
