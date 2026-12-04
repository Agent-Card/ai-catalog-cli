// Copyright AI-Catalog Contributors (https://github.com/Agent-Card/ai-catalog-cli)
// Copyright AGNTCY Contributors (https://github.com/agntcy)
// SPDX-License-Identifier: Apache-2.0

use colored::Colorize;

use crate::cache::CacheManager;
use crate::error::{Error, Result};
use crate::resolver::ResolvedEntry;

use super::{
    CATALOG_MIME_TYPE, OutputFormat, find_all_entries_in_registry, find_all_entries_in_scope,
    leaf_entries_of, pick_entry,
};

/// Show full details of a catalog entry by identifier.
///
/// `scope` restricts the search to a specific catalog (by registered name or URI).
/// `media_type` disambiguates when the entry resolves to a catalog:
///   - None or "application/ai-catalog+json" → show the catalog entry itself
///   - other → find the single child entry of that type and show it
///
/// `version` selects a specific version when multiple entries share the same identifier.
pub fn execute(
    identifier: &str,
    output: OutputFormat,
    scope: Option<&str>,
    media_type: Option<&str>,
    version: Option<&str>,
) -> Result<()> {
    let cache = CacheManager::new()?;

    let candidates = if let Some(scope_val) = scope {
        find_all_entries_in_scope(identifier, scope_val, &cache)?
    } else {
        find_all_entries_in_registry(identifier, &cache, None)?
    };

    let found = pick_entry(identifier, candidates, version)?;

    dispatch_show_entry(&found, output, media_type, &cache)
}

/// Core dispatch: handle media_type gating and catalog-vs-leaf branching.
/// Also used by `oci_show`.
pub(crate) fn dispatch_show_entry(
    found: &ResolvedEntry,
    output: OutputFormat,
    media_type: Option<&str>,
    cache: &CacheManager,
) -> Result<()> {
    let entry = &found.entry;
    if !entry.is_nested_catalog() {
        // Leaf entry — check media_type guard
        if let Some(mt) = media_type
            && entry.entry_type != mt
        {
            return Err(Error::Other(format!(
                "entry \"{}\" has type \"{}\" but --media-type \"{}\" was requested",
                entry.identifier, entry.entry_type, mt
            )));
        }
        return print_entry(found, &output, cache);
    }

    // Catalog entry — branch on --media-type
    match media_type {
        None | Some(CATALOG_MIME_TYPE) => print_entry(found, &output, cache),
        Some(mt) => {
            let leaves = leaf_entries_of(found, cache)?;
            let matches: Vec<&_> = leaves.iter().filter(|e| e.entry.entry_type == mt).collect();
            match matches.len() {
                0 => Err(Error::EntryNotFound(format!(
                    "no entries of type \"{mt}\" found in catalog \"{}\"",
                    entry.identifier
                ))),
                1 => print_entry(matches[0], &output, cache),
                n => Err(Error::Other(format!(
                    "{n} entries of type \"{mt}\" found in catalog \"{}\"; \
                     use --scope to narrow the search",
                    entry.identifier
                ))),
            }
        }
    }
}

fn print_entry(found: &ResolvedEntry, output: &OutputFormat, cache: &CacheManager) -> Result<()> {
    if let OutputFormat::Json = output {
        println!("{}", serde_json::to_string_pretty(&found.entry)?);
        return Ok(());
    }
    print_entry_table(found, cache);
    Ok(())
}

fn print_entry_table(found: &ResolvedEntry, cache: &CacheManager) {
    let entry = &found.entry;
    println!("{}", "─".repeat(60));
    println!("  {}  {}", "Identifier:".bold(), entry.identifier);
    if let Some(name) = &entry.display_name {
        println!("  {}  {}", "Name:".bold(), name);
    }
    println!("  {}  {}", "Type:".bold(), entry.entry_type);
    if let Some(desc) = &entry.description {
        println!("  {}  {}", "Description:".bold(), desc);
    }
    if let Some(ver) = &entry.version {
        println!("  {}  {}", "Version:".bold(), ver);
    }
    if let Some(updated) = &entry.updated_at {
        println!("  {}  {}", "Updated at:".bold(), updated);
    }
    if !entry.tags.is_empty() {
        println!("  {}  {}", "Tags:".bold(), entry.tags.join(", "));
    }
    if let Some(url) = &entry.url {
        println!("  {}  {}", "URL:".bold(), url);
    }
    if let Some(publisher) = &entry.publisher {
        println!(
            "  {}  {} ({})",
            "Publisher:".bold(),
            publisher.display_name,
            publisher.identifier
        );
    }
    if let Some(digest) = &entry.digest {
        println!("  {}  {}", "Digest:".bold(), digest);
    }
    for trust in &entry.trust_manifests {
        println!("  {}  {}", "Trust contributor:".bold(), trust.contributor);
        if let Some(signature) = &trust.signature {
            println!(
                "  {}  present (profile {}, not verified)",
                "Signature:".bold(),
                signature.profile
            );
        }
        if !trust.attestations.is_empty() {
            println!(
                "  {}  {} attestation(s)",
                "Attestations:".bold(),
                trust.attestations.len()
            );
        }
    }
    if let Some(extensions) = &entry.extensions
        && !extensions.is_empty()
    {
        println!("  {}:", "Extensions".bold());
        for (k, v) in extensions {
            println!("    {}: {}", k, v);
        }
    }

    // If this is a nested catalog entry, show its leaf entries
    if entry.is_nested_catalog() {
        print_nested_catalog_entries(found, cache);
    }

    println!("{}", "─".repeat(60));
}

fn print_nested_catalog_entries(found: &ResolvedEntry, cache: &CacheManager) {
    let leaf_entries = match leaf_entries_of(found, cache) {
        Ok(e) => e,
        Err(_) => return,
    };

    if leaf_entries.is_empty() {
        return;
    }

    println!(
        "  {}  {} entries",
        "Nested entries:".bold(),
        leaf_entries.len()
    );
    for resolved in leaf_entries.iter().take(10) {
        let e = &resolved.entry;
        let name = e.display_name.as_deref().unwrap_or("-");
        println!("    • {} ({})", e.identifier.cyan(), name);
    }
    if leaf_entries.len() > 10 {
        println!("    … and {} more", leaf_entries.len() - 10);
    }
}
