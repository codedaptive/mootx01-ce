pub(crate) trait EnvironmentBuild: Sized {
    fn with_telemetry(self, enable: bool) -> Self;
    fn commit(self) -> ort::Result<bool>;
}
