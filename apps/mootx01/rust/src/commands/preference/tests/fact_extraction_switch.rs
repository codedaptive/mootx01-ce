use crate::commands::preference::operation::Operation;
use crate::commands::preference::parse_switch::parse_switch;
use crate::commands::preference::switch_line::switch_line;
use crate::commands::preference::validate::validate;

#[test]
fn parse_switch_cases() {
    for (value, expected) in [
        ("on", Ok(true)),
        ("off", Ok(false)),
        ("yes", Err("invalid value 'yes' for 'fact-extraction'; allowed: on, off")),
        ("ON", Err("invalid value 'ON' for 'fact-extraction'; allowed: on, off")),
        ("", Err("invalid value '' for 'fact-extraction'; allowed: on, off")),
    ] {
        assert_eq!(parse_switch(value), expected.map_err(str::to_string), "{value:?}");
    }
}

#[test]
fn switch_line_cases() {
    for (enabled, expected) in [(true, "fact-extraction on\n"), (false, "fact-extraction off\n")] {
        assert_eq!(switch_line(enabled), expected, "{enabled}");
    }
}

#[test]
fn validate_switch_write_refusals() {
    for (key, value, expected) in [
        ("fact-extraction", "maybe", "invalid value 'maybe' for 'fact-extraction'; allowed: on, off"),
    ] {
        let operation = Operation::Set { key: key.into(), value: value.into() };
        assert_eq!(validate(&operation).unwrap_err(), expected, "{key}");
    }
}
