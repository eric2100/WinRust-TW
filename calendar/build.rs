fn main() {
    println!("cargo:rerun-if-changed=calendar.rc");
    embed_resource::compile("calendar.rc", embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
