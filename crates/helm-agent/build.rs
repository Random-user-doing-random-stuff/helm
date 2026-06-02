// Expose the build target triple to the agent at runtime so it can refuse an
// agent binary built for a different architecture (update_agent / ADR-0005).
fn main() {
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo:rustc-env=HELM_AGENT_TARGET={target}");
}
