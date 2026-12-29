// codechi:test zit
use super::{config_path, judge_vitisai_options, provider_options, temp_path, write_once};
use crate::judge_vitisai::JudgeVitisai;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Barrier;

fn settings(options: &[(&str, &str)]) -> JudgeVitisai {
    JudgeVitisai {
        experiment_features: vec!["PartitionBarrier".to_owned()],
        provider_options: options.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect(),
    }
}

fn map(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn config_path_names_the_config_by_its_digest_under_vitisai() {
    let cases: [(&str, &[u8], &str); 3] = [
        ("/cache", b"abc", "/cache/vitisai/vaip_config_ba7816bf8f01cfea.json"),
        ("/cache", b"", "/cache/vitisai/vaip_config_e3b0c44298fc1c14.json"),
        ("/other/dir", b"abc", "/other/dir/vitisai/vaip_config_ba7816bf8f01cfea.json"),
    ];
    for (cache, config, expected) in cases {
        assert_eq!(config_path(Path::new(cache), config), PathBuf::from(expected), "{cache} {config:?}");
    }
}

#[test]
fn provider_options_are_the_package_options_and_fek_config_file() {
    let file = "/cache/vitisai/vaip_config_ba7816bf8f01cfea.json";
    let cases = [
        (settings(&[]), map(&[("config_file", file)])),
        (settings(&[("graph_split_export_tensor_names", "/LayerNormalization_24_output_0")]),
         map(&[("config_file", file), ("graph_split_export_tensor_names", "/LayerNormalization_24_output_0")])),
    ];
    for (vitisai, expected) in cases {
        assert_eq!(provider_options(&vitisai, Path::new(file)), Ok(expected), "{vitisai:?}");
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let path = Path::new(std::ffi::OsStr::from_bytes(b"/cache/\xff.json"));
        assert_eq!(provider_options(&settings(&[]), path), Err("/cache/\u{FFFD}.json: the path is not UTF-8".to_owned()));
    }
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
const PARTITION_BARRIER_CONFIG: &str = "{\n  \"passes\": [\n    {\n      \"name\": \"vaiml_partition\",\n      \"vaiml_config\": {\n        \"experiment_features\": [\n          \"PartitionBarrier\"\n        ]\n      }\n    }\n  ]\n}";

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
#[test]
fn judge_vitisai_options_writes_nothing_off_windows_and_linux() {
    let vitisai = settings(&[("a", "1")]);
    for vitisai in [Some(&vitisai), None] {
        let cache = tempfile::tempdir().unwrap();
        assert_eq!(judge_vitisai_options(vitisai, cache.path()), Ok(BTreeMap::new()), "{vitisai:?}");
        assert!(!cache.path().join("vitisai").exists(), "{vitisai:?}");
    }
}

#[cfg(any(target_os = "windows", target_os = "linux"))]
#[test]
fn judge_vitisai_options_writes_the_config_on_windows_and_linux() {
    let vitisai = settings(&[("a", "1")]);
    let cache = tempfile::tempdir().unwrap();
    let file = cache.path().join("vitisai").join("vaip_config_b7ba458b4ec63ad7.json");
    let expected = map(&[("a", "1"), ("config_file", file.to_str().unwrap())]);
    assert_eq!(judge_vitisai_options(Some(&vitisai), cache.path()), Ok(expected));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), PARTITION_BARRIER_CONFIG);
    let empty = tempfile::tempdir().unwrap();
    assert_eq!(judge_vitisai_options(None, empty.path()), Ok(BTreeMap::new()));
}

#[test]
fn write_once_from_many_threads_leaves_the_bytes_and_no_temp_file() {
    let cache = tempfile::tempdir().unwrap();
    let folder = cache.path().join("vitisai");
    let path = folder.join("vaip_config.json");
    let barrier = Barrier::new(8);
    let results: Vec<Result<(), String>> = std::thread::scope(|scope| {
        let writers: Vec<_> = (0..8).map(|_| scope.spawn(|| {
            barrier.wait();
            write_once(&path, b"config bytes")
        })).collect();
        writers.into_iter().map(|writer| writer.join().unwrap()).collect()
    });
    assert_eq!(results, vec![Ok(()); 8]);
    assert_eq!(std::fs::read(&path).unwrap(), b"config bytes");
    let names: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(names, vec![std::ffi::OsString::from("vaip_config.json")]);
}

#[test]
fn temp_path_differs_on_each_call_for_the_same_path() {
    let path = Path::new("/cache/vitisai/vaip_config.json");
    let (first, second) = (temp_path(path), temp_path(path));
    let prefix = format!("/cache/vitisai/vaip_config.json.{}.", std::process::id());
    for temp in [&first, &second] {
        let temp = temp.to_str().unwrap();
        assert!(temp.starts_with(&prefix) && temp.ends_with(".tmp"), "{temp}");
    }
    assert_ne!(first, second);
}
