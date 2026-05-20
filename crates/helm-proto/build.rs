// Builds Rust types + gRPC client/server from proto/helm/v1/*.proto.
// Uses tonic-prost-build (the prost backend for tonic 0.14+).
// Vendored protoc so users don't need to install one.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protoc = protoc_bin_vendored::protoc_bin_path()?;
    // SAFETY: build scripts run single-threaded before any user code.
    unsafe { std::env::set_var("PROTOC", protoc) };

    let proto_root = "../../proto";

    let protos = [
        "helm/v1/metrics.proto",
        "helm/v1/commands.proto",
        "helm/v1/enrollment.proto",
        "helm/v1/agent.proto",
    ];

    let full_paths: Vec<String> = protos
        .iter()
        .map(|p| format!("{proto_root}/{p}"))
        .collect();

    tonic_prost_build::configure()
        .build_server(true)
        .build_client(true)
        .compile_protos(&full_paths, &[proto_root.to_string()])?;

    for p in &full_paths {
        println!("cargo:rerun-if-changed={p}");
    }
    println!("cargo:rerun-if-changed={proto_root}");

    Ok(())
}
