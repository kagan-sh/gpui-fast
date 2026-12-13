#![allow(clippy::disallowed_methods, reason = "build scripts are exempt")]

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_test_manifest();
    }
}

// The lib's test program imports TaskDialogIndirect, which only comctl32 v6 exports. Without this
// manifest Windows binds comctl32 v5 and refuses to start it (STATUS_ENTRYPOINT_NOT_FOUND). The
// link argument stays in this package, so applications still embed their own manifest.
fn embed_test_manifest() {
    let resource_dir = std::path::Path::new("resources/windows");
    let rc_file = resource_dir.join("gpui.rc");
    println!("cargo:rerun-if-changed={}", rc_file.display());
    println!(
        "cargo:rerun-if-changed={}",
        resource_dir.join("gpui.manifest.xml").display()
    );
    embed_resource::compile_for_everything(
        rc_file,
        embed_resource::ParamsIncludeDirs([resource_dir]),
    )
    .manifest_required()
    .unwrap();
}
