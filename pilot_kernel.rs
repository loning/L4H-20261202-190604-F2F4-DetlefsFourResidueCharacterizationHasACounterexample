use mathesis_proof_harness::{Shard, kernel};
use mathesis_verifier::{Checker, Environment, Request, Verdict, digest};
use std::{fs, path::PathBuf, time::Duration};

#[tokio::main]
async fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    let [_, name, source, output] = args.as_slice() else {
        return Err("usage: pilot_kernel <cs|physics> <input> <output>".into());
    };
    let expected = match name.as_str() {
        "cs" => Verdict::Proved,
        "physics" => Verdict::Disproved,
        _ => return Err("unknown pilot".into()),
    };
    let source = PathBuf::from(source);
    let output = PathBuf::from(output);
    let read = |name| fs::read_to_string(source.join(name)).map_err(|e| e.to_string());
    let target = read("Target.lean")?;
    let solution = read("Solution.lean")?;
    let workspace = PathBuf::from("/opt/lean-workspace");
    let environment = Environment::read(&workspace)?;
    let request = Request {
        target_digest: digest(&target),
        toolchain: environment.label(),
        target,
        solution,
        modules: Default::default(),
        required_declaration: None,
        inspect_constants: Vec::new(),
    };
    let shard = Shard {
        id: name.clone(),
        request: 0,
        title: String::new(),
        source_url: String::new(),
        environment,
        environment_files: Default::default(),
        input_digest: String::new(),
        verification: request,
    };
    let checker = Checker {
        workspace,
        scratch: std::env::temp_dir(),
        timeout: Duration::from_secs(1200),
    };
    let comparison = kernel::check(&shard, &checker.workspace, &checker.scratch).await?;
    fs::write(output.join("kernel.log"), &comparison.report).map_err(|e| e.to_string())?;
    let receipt = checker.verify(&shard.verification).await;
    let result = serde_json::json!({
        "stage": "preflight",
        "case": name,
        "target_sha256": shard.verification.target_digest,
        "solution_sha256": digest(&shard.verification.solution),
        "comparison": &comparison,
        "receipt": &receipt,
    });
    let bytes = serde_json::to_vec_pretty(&result).map_err(|e| e.to_string())?;
    fs::write(output.join("preflight.json"), bytes).map_err(|e| e.to_string())?;
    if !comparison.matches(&shard) || receipt.verdict != expected {
        return Err(format!("kernel or Lean verification failed: {}", receipt.reason));
    }
    println!("{name} accepted");
    Ok(())
}
