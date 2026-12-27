fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A vendored protoc keeps `cargo build` and the Docker build free of
    // system dependencies.
    let protoc = protoc_bin_vendored::protoc_bin_path()?;
    unsafe { std::env::set_var("PROTOC", protoc) };

    println!("cargo:rerun-if-changed=proto/customer.proto");
    tonic_prost_build::compile_protos("proto/customer.proto")?;
    Ok(())
}
