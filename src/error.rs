#[derive(Clone, Debug, thiserror::Error)]
pub enum ZygiskNextError {
    #[error("Failed to install a PLT hook")]
    PltHookError,
    #[error("Failed to install an inline hook")]
    InlineHookError,
    #[error("Failed to remove an inline hook")]
    InlineUnhookError,
    #[error("Failed to create a symbol resolver")]
    SymbolResolverError,
    #[error("Unable to connect to the companion process")]
    ConnectCompanionError,
    #[error("Failed to register a runtime-specific module")]
    RegisterModuleError,
}
