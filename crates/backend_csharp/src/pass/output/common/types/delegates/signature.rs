//! Renders bare function pointer delegates through the `signature.cs` template, grouped per output file.
//!
//! These are simple `[UnmanagedFunctionPointer(CallingConvention.Cdecl)]` delegate declarations
//! for Rust `extern "C" fn(...)` types, as opposed to the full wrapper classes produced by
//! the `class` pass for named callbacks.

use crate::lang::types::csharp;
use crate::lang::types::kind::{DelegateKind, TypeKind};
use crate::output::{FileType, Output};
use crate::pass::{OutputResult, PassInfo, model, output};
use interoptopus_backends::template::Context;
use std::collections::HashMap;

#[derive(Default)]
pub struct Config {}

pub struct Pass {
    info: PassInfo,
    delegates: HashMap<Output, Vec<String>>,
}

impl Pass {
    #[must_use]
    pub fn new(_: Config) -> Self {
        Self { info: PassInfo { name: file!() }, delegates: HashMap::default() }
    }

    pub fn process(
        &mut self,
        _pass_meta: &mut crate::pass::PassMeta,
        output_master: &output::common::master::Pass,
        types: &model::common::types::all::Pass,
        conversion: &output::common::conversion::unmanaged_conversion::Pass,
    ) -> OutputResult {
        let templates = output_master.templates();
        // Bare delegates have no managed wrapper. Rust bool only permits 0 and 1,
        // whereas ffi::Bool can carry any byte.
        let primitive_bool = csharp::primitive_bool();

        for file in output_master.outputs_of(FileType::Csharp) {
            let mut rendered = Vec::new();

            for (type_id, ty) in types.iter() {
                if !output_master.type_belongs_to(*type_id, file) {
                    continue;
                }

                let delegate = match &ty.kind {
                    TypeKind::Delegate(d) if d.kind == DelegateKind::Signature => d,
                    _ => continue,
                };
                let signature = &delegate.signature;
                let name = &ty.name;

                let rval = if signature.rval == primitive_bool {
                    "bool"
                } else {
                    types.get(signature.rval).map_or("void", |t| conversion.by_value_name(signature.rval, &t.name))
                };

                let mut args: Vec<HashMap<String, String>> = Vec::new();
                for arg in &signature.arguments {
                    let Some(ty) = types.get(arg.ty) else {
                        continue;
                    };
                    let native_type = if arg.ty == primitive_bool {
                        "[MarshalAs(UnmanagedType.U1)] bool"
                    } else {
                        conversion.by_value_name(arg.ty, &ty.name)
                    };
                    let mut m = HashMap::new();
                    m.insert("name".to_string(), arg.name.clone());
                    m.insert("native_type".to_string(), native_type.to_string());
                    args.push(m);
                }

                let mut context = Context::new();
                context.insert("name", name);
                context.insert("visibility", &ty.visibility.to_string());
                context.insert("rval", rval);
                context.insert("returns_bool", &(signature.rval == primitive_bool));
                let uses_ffi_bool = signature
                    .arguments
                    .iter()
                    .map(|arg| arg.ty)
                    .chain([signature.rval])
                    .any(|id| id != primitive_bool && conversion.is_bool(id));
                context.insert("uses_ffi_bool", &uses_ffi_bool);
                context.insert("args", &args);

                let r = templates.render("common/types/delegate/signature.cs", &context)?;
                rendered.push(r);
            }

            rendered.sort();
            self.delegates.insert(file.clone(), rendered);
        }

        Ok(())
    }

    #[must_use]
    pub fn delegates_for(&self, output: &Output) -> Option<&[String]> {
        self.delegates.get(output).map(std::vec::Vec::as_slice)
    }
}
