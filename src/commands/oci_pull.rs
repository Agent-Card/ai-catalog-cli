// Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
// Copyright AGNTCY Contributors (https://github.com/agntcy)
// SPDX-License-Identifier: Apache-2.0

use super::{OCI_PREFIX, find_all_entries_in_registry, pick_entry, pull::dispatch_pull};
use crate::cache::CacheManager;
use crate::error::Result;

/// Pull an OCI-sourced catalog entry by identifier and write its content to disk.
///
/// Only searches catalogs added via `oci add`. If `output_path` is a directory
/// (or omitted), a filename is derived from the identifier.
pub fn execute(
    identifier: &str,
    output_path: Option<&str>,
    media_type: Option<&str>,
    version: Option<&str>,
) -> Result<()> {
    let cache = CacheManager::new()?;

    let candidates = find_all_entries_in_registry(identifier, &cache, Some(OCI_PREFIX))?;
    if candidates.is_empty() {
        return Err(crate::error::Error::EntryNotFound(format!(
            "{identifier} — run `ai-catalog oci search {identifier}` or `ai-catalog oci add <name> <layout-dir>` first"
        )));
    }
    let entry = pick_entry(identifier, candidates, version)?;

    dispatch_pull(&entry, output_path, media_type, &cache)
}
