#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppResult {
    Continue,
    Background,
    Exit,
    Restart,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    PermissionDenied,
    ManifestInvalid,
    ManifestMissing,
    InvalidIPC,
    ServiceUnavailable,
    FilesystemError,
    NetworkUnavailable,
    Timeout,
    OutOfMemory,
    WindowClosed,
    UnsupportedFeature,
    Unknown,
}
