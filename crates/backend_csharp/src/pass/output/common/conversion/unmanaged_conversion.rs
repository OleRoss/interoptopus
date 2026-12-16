//! Provides conversion expressions for managed/unmanaged type marshalling.

use crate::lang::TypeId;
use crate::lang::types::ManagedConversion;
use crate::lang::types::kind::{TypeKind, TypePattern};
use crate::pass::{OutputResult, PassInfo, model};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Config {}

pub struct Pass {
    info: PassInfo,
    conversions: HashMap<TypeId, ManagedConversion>,
    bool_types: HashSet<TypeId>,
}

impl Pass {
    #[must_use]
    pub fn new(_: Config) -> Self {
        Self { info: PassInfo { name: file!() }, conversions: HashMap::default(), bool_types: HashSet::new() }
    }

    pub fn process(
        &mut self,
        _pass_meta: &mut crate::pass::PassMeta,
        managed_conversion: &model::common::types::info::managed_conversion::Pass,
        types: &model::common::types::all::Pass,
    ) -> OutputResult {
        for (type_id, ty) in types.iter() {
            if matches!(ty.kind, TypeKind::TypePattern(TypePattern::Bool)) {
                self.bool_types.insert(*type_id);
            }
            if let Some(mc) = managed_conversion.managed_conversion(*type_id) {
                self.conversions.insert(*type_id, mc);
            }
        }

        Ok(())
    }

    // Delegates and UnmanagedCallersOnly bypass LibraryImport's custom marshallers.
    // On Apple ARM64, a byte and a one-byte struct use different stack slots.
    // Only lower by-value arguments and returns here. Fields keep their storage type.
    pub(crate) fn is_bool(&self, ty: TypeId) -> bool {
        self.bool_types.contains(&ty)
    }

    pub(crate) fn by_value_name<'a>(&self, ty: TypeId, name: &'a str) -> &'a str {
        if self.is_bool(ty) { "byte" } else { name }
    }

    pub(crate) fn by_value_to_managed(&self, ty: TypeId, expr: &str) -> String {
        if self.is_bool(ty) {
            format!("Bool.Marshaller.ConvertToManaged({expr})")
        } else {
            format!("{expr}{}", self.to_managed_suffix(ty))
        }
    }

    pub(crate) fn by_value_to_unmanaged_suffix(&self, ty: TypeId) -> &'static str {
        if ty == crate::lang::types::csharp::primitive_bool() {
            ".ToPrimitive()"
        } else if self.is_bool(ty) {
            ".ToUnmanaged()"
        } else {
            self.to_unmanaged_suffix(ty)
        }
    }

    #[must_use]
    pub fn to_unmanaged_suffix(&self, ty: TypeId) -> &'static str {
        match self.conversions.get(&ty) {
            Some(ManagedConversion::AsIs) => "",
            Some(ManagedConversion::To) => ".ToUnmanaged()",
            Some(ManagedConversion::Into) => ".IntoUnmanaged()",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn to_managed_suffix(&self, ty: TypeId) -> &'static str {
        match self.conversions.get(&ty) {
            Some(ManagedConversion::AsIs) => "",
            Some(ManagedConversion::To) => ".ToManaged()",
            Some(ManagedConversion::Into) => ".IntoManaged()",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn to_unmanaged_name(&self, ty: TypeId) -> &'static str {
        match self.conversions.get(&ty) {
            Some(ManagedConversion::AsIs) => "",
            Some(ManagedConversion::To) => "ToUnmanaged",
            Some(ManagedConversion::Into) => "IntoUnmanaged",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn to_managed_name(&self, ty: TypeId) -> &'static str {
        match self.conversions.get(&ty) {
            Some(ManagedConversion::AsIs) => "",
            Some(ManagedConversion::To) => "ToManaged",
            Some(ManagedConversion::Into) => "IntoManaged",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }

    #[must_use]
    pub fn as_unmanaged_suffix(&self, ty: TypeId) -> &'static str {
        match self.conversions.get(&ty) {
            Some(ManagedConversion::AsIs) => "",
            Some(ManagedConversion::To) => ".AsUnmanaged()",
            Some(ManagedConversion::Into) => ".AsUnmanaged()",
            None => panic!("Unknown conversion for type {ty:?}"),
        }
    }
}
