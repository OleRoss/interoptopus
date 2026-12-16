use interoptopus::{callback, ffi, function};

#[ffi(export = unique)]
pub fn sum_u32(a: u32, b: u32) -> u32 {
    a + b
}

#[test]
fn basic() {
    test_output!("Interop.cs", [function!(sum_u32)]);
}

callback!(Predicate(value: ffi::Bool) -> ffi::Bool);

interoptopus::plugin!(BooleanPlugin {
    fn invert(value: ffi::Bool) -> ffi::Bool;
    fn register(callback: Predicate);
});

#[test]
fn bool_signatures() {
    use interoptopus::lang::plugin::PluginInfo;
    use interoptopus_csharp::DotnetLibrary;
    use interoptopus_csharp::dispatch::Dispatch;

    let files = DotnetLibrary::builder(BooleanPlugin::inventory())
        .dispatch(Dispatch::plugin_defaults_with("My.Company"))
        .build()
        .process()
        .unwrap();
    let common = files.buffer("Interop.Common.cs").unwrap();
    let plugin = files.buffer("Interop.Plugin.cs").unwrap();
    let api = files.buffer("Interop.User.cs").unwrap();

    assert!(common.contains("delegate byte PredicateNative(byte value, IntPtr callback_data)"));
    assert!(common.contains("delegate Bool PredicateDelegate(Bool value)"));
    assert!(plugin.contains("static byte invert(byte value)"));
    assert!(api.contains("static abstract Bool Invert(Bool value)"));
}
