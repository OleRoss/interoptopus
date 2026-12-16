//! Renders class-based delegate type definitions through the `all.cs` template, grouped per output file.
//!
//! These are full wrapper classes for named callbacks (with data pointers), including
//! `Unmanaged` structs, marshallers, and trampoline methods.

use crate::lang::types::kind::{DelegateKind, Primitive, TypeKind};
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
        unmanaged_names: &output::common::conversion::unmanaged_names::Pass,
        unmanaged_conversion: &output::common::conversion::unmanaged_conversion::Pass,
    ) -> OutputResult {
        let templates = output_master.templates();

        for file in output_master.outputs_of(FileType::Csharp) {
            let mut rendered_delegates = Vec::new();

            for (type_id, ty) in types.iter() {
                if !output_master.type_belongs_to(*type_id, file) {
                    continue;
                }

                let delegate = match &ty.kind {
                    TypeKind::Delegate(d) if d.kind == DelegateKind::Class => d,
                    _ => continue,
                };
                let signature = &delegate.signature;
                let name = &ty.name;

                // Determine return type info
                let rval_kind = types.get(signature.rval).map(|t| &t.kind);
                let rval_managed = types.get(signature.rval).map_or_else(|| "void".to_string(), |t| t.name.clone());
                let is_void = matches!(rval_kind, Some(TypeKind::Primitive(Primitive::Void)));

                let rval_unmanaged = unmanaged_names.name(signature.rval).unwrap_or(&rval_managed);
                let rval_unmanaged = unmanaged_conversion.by_value_name(signature.rval, rval_unmanaged);

                let mut args = Vec::new();
                let mut managed_args = Vec::new();
                let mut native_args = Vec::new();
                for arg in &signature.arguments {
                    let Some(arg_managed) = types.get(arg.ty).map(|t| &t.name) else {
                        continue;
                    };

                    let arg_unmanaged = unmanaged_names.name(arg.ty).unwrap_or(arg_managed);
                    let arg_unmanaged = unmanaged_conversion.by_value_name(arg.ty, arg_unmanaged);
                    args.push(HashMap::from([("name", arg.name.as_str()), ("managed_type", arg_managed.as_str()), ("unmanaged_name", arg_unmanaged)]));
                    managed_args.push(unmanaged_conversion.by_value_to_managed(arg.ty, &arg.name));
                    native_args.push(format!("{}{}", arg.name, unmanaged_conversion.by_value_to_unmanaged_suffix(arg.ty)));
                }
                native_args.push("_data".to_string());

                let mut managed_call = format!("_managed({})", managed_args.join(", "));
                let mut native_call = format!("__target({})", native_args.join(", "));
                if !is_void {
                    managed_call.push_str(unmanaged_conversion.by_value_to_unmanaged_suffix(signature.rval));
                    native_call = unmanaged_conversion.by_value_to_managed(signature.rval, &native_call);
                }

                let mut context = Context::new();
                context.insert("name", name);
                context.insert("is_void", &is_void);
                context.insert("visibility", &ty.visibility.to_string());
                context.insert("rval_managed", &rval_managed);
                context.insert("rval_unmanaged_name", &rval_unmanaged);
                context.insert("managed_call", &managed_call);
                context.insert("native_call", &native_call);
                context.insert("args", &args);

                let rendered = templates.render("common/types/delegate/class.cs", &context)?;
                rendered_delegates.push(rendered);
            }

            rendered_delegates.sort();
            self.delegates.insert(file.clone(), rendered_delegates);
        }

        Ok(())
    }

    #[must_use]
    pub fn delegates_for(&self, output: &Output) -> Option<&[String]> {
        self.delegates.get(output).map(std::vec::Vec::as_slice)
    }
}
