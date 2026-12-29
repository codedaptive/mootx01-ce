/// True when a serve must refuse to start: the posture is frozen and the
/// resident HTTP transport was asked for (`MOOTX01_HTTP_PORT` non-empty). The
/// resident transport runs background workers that write the estate, and a
/// frozen serve never writes.
pub fn frozen_http_refused(
    posture: crate::estate_posture::EstatePosture,
    http_port: &str,
) -> bool {
    posture.is_frozen() && !http_port.is_empty()
}
