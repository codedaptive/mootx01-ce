// codechi:test zit
#[test]
fn a_rung_the_cache_dir_cannot_serve_is_refused_before_the_builder_is_configured() {
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::path::Path;

    use super::open_rung_session;
    use crate::{ComputeUnit, OnnxRuntimeError, RungError};

    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<(ComputeUnit, Option<&Path>, RungError)> = vec![
        (ComputeUnit::Gpu, None, RungError::Providers(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::Gpu })),
        (
            ComputeUnit::NeuralEngine,
            None,
            RungError::Providers(OnnxRuntimeError::CacheDirRequired { unit: ComputeUnit::NeuralEngine }),
        ),
    ];
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        use std::path::PathBuf;

        rows.push((
            ComputeUnit::Gpu,
            Some(Path::new(OsStr::from_bytes(&[0xff]))),
            RungError::Providers(OnnxRuntimeError::CacheDirNotUtf8(PathBuf::from(OsStr::from_bytes(&[0xff])))),
        ));
    }
    for (unit, cache_dir, expected) in rows {
        let configured = Cell::new(0);
        let opened = open_rung_session(unit, Path::new("/models/model.onnx"), cache_dir, &BTreeMap::new(), |builder| {
            configured.set(configured.get() + 1);
            Ok(builder)
        });
        match opened {
            Err(error) => assert_eq!(error, expected, "{unit:?} {cache_dir:?}"),
            Ok(opened) => panic!("unexpected {opened:?}"),
        }
        assert_eq!(configured.get(), 0, "{unit:?} {cache_dir:?}");
    }
}
