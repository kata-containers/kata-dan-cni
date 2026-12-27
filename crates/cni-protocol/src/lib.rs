// Copyright (c) 2026 Kata Containers community
// SPDX-License-Identifier: Apache-2.0

mod command;
mod config;
mod delegate;
mod environment;
mod error;
mod result;

pub use command::CniCommand;
pub use config::{
    cni_version_at_least_0_4, CniNetConf, NetConf, NetConfList, PluginConf, PLUGIN_TYPE,
    SUPPORTED_CNI_VERSIONS,
};
pub use delegate::DelegateExecutor;
pub use environment::{validate_attachment_identity, CniEnvironment};
pub use error::{CniError, CniErrorCode, CniErrorResponse};
pub use result::version_response;

fn validate_identifier(
    value: &str,
    field: &str,
    code: CniErrorCode,
    message: &str,
) -> Result<(), CniError> {
    let mut bytes = value.bytes();
    if bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric())
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
    {
        return Ok(());
    }
    Err(CniError::new(
        code,
        message,
        format!("{field} must start with an ASCII alphanumeric and contain only ASCII alphanumerics, '_', '.', or '-'"),
    ))
}
