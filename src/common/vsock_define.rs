// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2025-2026 KylinSoft Co., Ltd. <https://www.kylinos.cn/>
// See LICENSES for license details.

#![allow(dead_code)]

/// Default vsock CID for the TEE-side bridge. Used as a fallback when the
/// `VSOCK_CID` environment variable is unset or unparseable.
pub const VSOCK_SERVER_CID: u32 = 103;
pub const VSOCK_PORT: u32 = 9999;

/// Resolve the vsock CID at runtime.
///
/// Reads the `VSOCK_CID` environment variable and falls back to
/// [`VSOCK_SERVER_CID`] if it is unset, empty, or fails to parse as a `u32`.
///
/// This indirection exists because the CID is fixed in legacy Linux/QEMU
/// deployments (where the const baked at build time was sufficient) but
/// must be configurable on Android, where the AVF / VirtualizationService
/// dynamically assigns a CID to each pVM. The host-side launcher (e.g.
/// `tee-proxy-app`'s `CaProcessManager`) sets `VSOCK_CID` in the child
/// process environment immediately before exec'ing the CA binary.
pub fn vsock_server_cid() -> u32 {
    std::env::var("VSOCK_CID")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(VSOCK_SERVER_CID)
}
