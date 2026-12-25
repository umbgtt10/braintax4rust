// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

use crate::counting::signature_scorer::SignatureScorer;
use crate::counting::trait_info::TraitInfo;
use crate::traits::source_path::SourcePath;
use syn::Item;
use syn::ItemTrait;
use syn::TraitItem;
use syn::parse_file;

pub struct TraitRegistryBuilder {
    traits: BTreeMap<String, TraitInfo>,
}

impl TraitRegistryBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self {
            traits: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn build(mut self, files: &[(SourcePath, String)]) -> BTreeMap<String, TraitInfo> {
        for (_, source) in files {
            self.scan_trait_definitions(source);
        }
        for (_, source) in files {
            self.scan_trait_impls(source);
        }
        self.traits
    }

    pub fn trait_info(trait_item: &ItemTrait) -> TraitInfo {
        let methods = trait_item
            .items
            .iter()
            .filter(|i| matches!(i, TraitItem::Fn(_)))
            .count() as u32;
        let assoc_types = trait_item
            .items
            .iter()
            .filter(|i| matches!(i, TraitItem::Type(_)))
            .count() as u32;
        let supertraits = trait_item
            .supertraits
            .iter()
            .filter(|bound| !SignatureScorer::is_marker_supertrait(bound))
            .count() as u32;
        TraitInfo::new(methods, assoc_types, supertraits, 0)
    }

    fn record_impl(&mut self, item: &Item) {
        let Item::Impl(item_impl) = item else {
            return;
        };
        let Some((path, _)) = &item_impl.trait_ else {
            return;
        };
        let name = path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();
        if let Some(info) = self.traits.get_mut(&name) {
            info.count_impl();
        }
    }

    fn scan_trait_definitions(&mut self, source: &str) {
        let Ok(syntax) = parse_file(source) else {
            return;
        };
        for item in &syntax.items {
            if let Item::Trait(trait_item) = item {
                let name = trait_item.ident.to_string();
                self.traits.insert(name, Self::trait_info(trait_item));
            }
        }
    }

    fn scan_trait_impls(&mut self, source: &str) {
        let Ok(syntax) = parse_file(source) else {
            return;
        };
        for item in &syntax.items {
            self.record_impl(item);
        }
    }
}

impl Default for TraitRegistryBuilder {
    fn default() -> Self {
        Self::new()
    }
}
