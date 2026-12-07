// Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
// Copyright AGNTCY Contributors (https://github.com/agntcy)
// SPDX-License-Identifier: Apache-2.0

pub mod catalog_add;
pub mod catalog_list;
pub mod catalog_remove;
pub mod catalog_update;
pub mod oci_add;
pub mod oci_pull;
pub mod oci_search;
pub mod oci_show;
pub mod pull;
pub mod search;
pub mod show;

use std::collections::HashSet;

use ai_catalog::{AiCatalog, CatalogEntry};

use crate::cache::CacheManager;
use crate::error::{Error, Result};
use crate::resolver::{REGISTRY, ResolvedEntry, Resolver, cli_extension};

pub const CATALOG_MIME_TYPE: &str = "application/ai-catalog+json";

/// Registry identifier prefix of catalogs registered from an OCI image layout.
pub const OCI_PREFIX: &str = "urn:ai-catalog:oci:";

/// Wrap search results in a catalog. Nested catalogs may legally reuse an
/// identifier, so the flattened list is de-duplicated to keep the document
/// valid: `(identifier, version)` must be unique.
pub(crate) fn catalog_of(entries: impl IntoIterator<Item = CatalogEntry>) -> AiCatalog {
    let mut seen = HashSet::new();
    let entries = entries
        .into_iter()
        .filter(|e| seen.insert((e.identifier.clone(), e.version.clone())))
        .collect();
    AiCatalog {
        spec_version: crate::SUPPORTED_SPEC_VERSION.to_string(),
        host: None,
        entries,
        signature: None,
        additional_signatures: None,
        extensions: None,
        extra_fields: Default::default(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Json,
}

/// Find all entries matching `identifier` in the registered catalogs, across all versions.
pub(crate) fn find_all_entries_in_registry(
    identifier: &str,
    cache: &CacheManager,
    prefix: Option<&str>,
) -> Result<Vec<ResolvedEntry>> {
    let mut resolver = Resolver::offline(cache)?;
    resolver.walk_registry(prefix)?;
    Ok(resolver
        .into_found()
        .into_iter()
        .filter(|f| {
            f.entry.identifier == identifier
                && (prefix.is_none() || f.source_catalog_url != REGISTRY)
        })
        .collect())
}

/// Find all entries matching `identifier` within a specific scope, across all versions.
pub(crate) fn find_all_entries_in_scope(
    identifier: &str,
    scope: &str,
    cache: &CacheManager,
) -> Result<Vec<ResolvedEntry>> {
    if scope.contains("://") {
        let mut resolver = Resolver::online(cache)?;
        resolver.fetch(scope)?;
        return Ok(resolver
            .into_found()
            .into_iter()
            .filter(|f| f.entry.identifier == identifier)
            .collect());
    }
    let registry = cache.read_registry()?;
    let catalog_entry = registry
        .entries
        .iter()
        .find(|e| {
            e.display_name
                .as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case(scope))
                || cli_extension(e)
                    .and_then(|m| m.get("sourceUrl"))
                    .and_then(|v| v.as_str())
                    .is_some_and(|s| s.eq_ignore_ascii_case(scope))
        })
        .ok_or_else(|| {
            Error::CatalogNotFound(format!(
                "no catalog matching \"{scope}\" found. Use `ai-catalog catalog list` to see registered catalogs."
            ))
        })?;
    let mut resolver = Resolver::offline(cache)?;
    resolver.descend(catalog_entry, REGISTRY)?;
    Ok(resolver
        .into_found()
        .into_iter()
        .filter(|f| f.entry.identifier == identifier)
        .collect())
}

/// From a list of candidates (all sharing the same identifier), pick one entry.
///
/// - If `version` is given, filter to that version; error if none match.
/// - If exactly one candidate remains, return it.
/// - If multiple remain, error listing the available versions.
pub(crate) fn pick_entry(
    identifier: &str,
    mut candidates: Vec<ResolvedEntry>,
    version: Option<&str>,
) -> Result<ResolvedEntry> {
    if candidates.is_empty() {
        return Err(Error::EntryNotFound(identifier.to_string()));
    }
    if let Some(ver) = version {
        candidates.retain(|c| c.entry.version.as_deref() == Some(ver));
        if candidates.is_empty() {
            return Err(Error::EntryNotFound(format!(
                "{identifier}@{ver} — version not found"
            )));
        }
    }
    if candidates.len() == 1 {
        return Ok(candidates.remove(0));
    }
    // Multiple versions present — list them and ask the user to specify.
    let versions: Vec<String> = candidates
        .iter()
        .map(|c| {
            c.entry
                .version
                .as_deref()
                .unwrap_or("<no version>")
                .to_string()
        })
        .collect();
    Err(Error::Other(format!(
        "\"{identifier}\" has {} versions: {}\n  Use --version <version> to select one.",
        versions.len(),
        versions.join(", ")
    )))
}

/// The entries that are not catalogs, of the registered catalogs.
pub(crate) fn leaf_entries_in_registry(
    cache: &CacheManager,
    prefix: Option<&str>,
) -> Result<Vec<ResolvedEntry>> {
    let mut resolver = Resolver::offline(cache)?;
    resolver.walk_registry(prefix)?;
    Ok(resolver
        .into_found()
        .into_iter()
        .filter(|f| !f.entry.is_nested_catalog())
        .collect())
}

/// The entries that are not catalogs, of the catalog `entry` points to or embeds.
pub(crate) fn leaf_entries_of(
    found: &ResolvedEntry,
    cache: &CacheManager,
) -> Result<Vec<ResolvedEntry>> {
    let mut resolver = Resolver::offline(cache)?;
    resolver.descend(&found.entry, &found.source_catalog_url)?;
    Ok(resolver
        .into_found()
        .into_iter()
        .filter(|f| !f.entry.is_nested_catalog())
        .collect())
}
