// codechi:test zit
use crate::cli::{Command, ModelsCommand};

#[cfg(windows)]
const ABSOLUTE: &str = "C:\\abs\\onnxruntime.dll";
#[cfg(not(windows))]
const ABSOLUTE: &str = "/abs/lib.so";

#[test]
fn ort_library_arguments() {
    let cases: &[(&[&str], Option<Command>)] = &[
        (&["models", "ort-library", ABSOLUTE], Some(Command::Models(ModelsCommand::OrtLibrary { path: ABSOLUTE.into() }))),
        (&["models", "ort-library"], None),
        (&["models", "ort-library", "/a", "/b"], None),
        (&["models", "ort-library", "rel/lib.so"], None),
        (&["models", "ort-library", "--help"], Some(Command::HelpFor("models"))),
    ];
    for (args, expected) in cases {
        let result = crate::cli::parse(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
        match expected {
            Some(command) => assert_eq!(result.unwrap(), *command, "{args:?}"),
            None => assert!(result.is_err(), "{args:?}: {result:?}"),
        }
    }
}
