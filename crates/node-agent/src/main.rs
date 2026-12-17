use nelroot_cloud_node::{
    default_credentials_path, default_identity_path, detect_capabilities, enroll, heartbeat,
    revoke_credentials, rotate_credentials, NodeIdentity,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("status") | None => {
            let capabilities = detect_capabilities();
            println!(
                "{}",
                serde_json::to_string_pretty(&capabilities).expect("capabilities serialize")
            );
        }
        Some("check") => {
            let capabilities = detect_capabilities();
            println!("NELRoot Node preflight");
            println!("OS: {}", capabilities.operating_system);
            println!("Architecture: {:?}", capabilities.architecture);
            println!("Logical CPUs: {}", capabilities.resources.logical_cpus);
            println!(
                "Total memory: {} MiB",
                capabilities.resources.memory_total_mb
            );
            if capabilities.architecture == nelroot_cloud_node::NodeArchitecture::Unsupported {
                eprintln!("This architecture is not supported by NELRoot Cloud 1.0.");
                std::process::exit(2);
            }
            if capabilities.resources.memory_total_mb < 512 {
                eprintln!("Warning: less than 512 MiB total memory detected.");
            }
            println!("Preflight completed. This build does not accept workloads.");
        }
        Some("identity") => {
            let Some(path) = default_identity_path() else {
                eprintln!("Could not determine the user configuration directory.");
                std::process::exit(2);
            };
            let identity = NodeIdentity::generate();
            match identity.save_new(&path) {
                Ok(()) => {
                    println!("Node identity created at: {}", path.display());
                    println!("Public key: {}", identity.public_key_hex);
                    println!("Keep the private identity file secret.");
                }
                Err(error) => {
                    eprintln!("Could not create node identity: {error}");
                    std::process::exit(2);
                }
            }
        }
        Some("enroll") => {
            let Some(url) = option_value(&args, "--url") else {
                usage_error("enroll requires --url URL and --name NAME");
            };
            let Some(name) = option_value(&args, "--name") else {
                usage_error("enroll requires --url URL and --name NAME");
            };
            let (Some(identity_path), Some(credentials_path)) =
                (default_identity_path(), default_credentials_path())
            else {
                usage_error("could not determine the user configuration directory");
            };
            let provider_kind = option_value(&args, "--provider-kind").unwrap_or("community");
            if provider_kind != "community" && provider_kind != "professional" {
                usage_error("--provider-kind must be community or professional");
            }
            let organization_name = option_value(&args, "--organization");
            let region = option_value(&args, "--region");
            match enroll(
                url,
                name,
                &identity_path,
                &credentials_path,
                provider_kind,
                organization_name,
                region,
            ) {
                Ok(credentials) => {
                    println!("Node enrolled successfully.");
                    println!("Node ID: {}", credentials.node_id);
                    println!(
                        "Credentials saved securely to: {}",
                        credentials_path.display()
                    );
                    println!("This node is registered but cannot execute workloads.");
                }
                Err(error) => {
                    eprintln!("Enrollment failed: {error}");
                    std::process::exit(2);
                }
            }
        }
        Some("heartbeat") => {
            let Some(path) = default_credentials_path() else {
                usage_error("could not determine the user configuration directory");
            };
            match heartbeat(&path) {
                Ok(status) => println!("Node heartbeat accepted. Status: {status}"),
                Err(error) => {
                    eprintln!("Heartbeat failed: {error}");
                    std::process::exit(2);
                }
            }
        }
        Some("rotate") => {
            let Some(path) = default_credentials_path() else {
                usage_error("could not determine the user configuration directory");
            };
            match rotate_credentials(&path) {
                Ok(node_id) => println!("Credentials rotated successfully for node {node_id}."),
                Err(error) => {
                    eprintln!("Credential rotation failed: {error}");
                    std::process::exit(2);
                }
            }
        }
        Some("revoke") => {
            let Some(path) = default_credentials_path() else {
                usage_error("could not determine the user configuration directory");
            };
            eprintln!("This permanently revokes this node's API token. Continue? [y/N]");
            let mut confirmation = String::new();
            if std::io::stdin().read_line(&mut confirmation).is_err()
                || !matches!(confirmation.trim(), "y" | "Y" | "yes" | "YES")
            {
                println!("Revocation cancelled.");
                return;
            }
            match revoke_credentials(&path) {
                Ok(node_id) => println!("Node {node_id} revoked. Local credentials removed."),
                Err(error) => {
                    eprintln!("Node revocation failed: {error}");
                    std::process::exit(2);
                }
            }
        }
        Some("help") | Some("--help") | Some("-h") => print_help(),
        Some(other) => {
            eprintln!("Unknown command: {other}");
            print_help();
            std::process::exit(2);
        }
    }
}

fn option_value<'a>(args: &'a [String], option: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|pair| pair[0] == option)
        .map(|pair| pair[1].as_str())
}

fn usage_error(message: &str) -> ! {
    eprintln!("{message}");
    print_help();
    std::process::exit(2);
}

fn print_help() {
    println!("ncloud-node [status|check|identity|enroll|heartbeat|rotate|revoke|help]");
    println!("  status                 Print local node capabilities as JSON");
    println!("  check                  Run a read-only provider preflight");
    println!("  identity               Create a local Ed25519 node identity");
    println!("  enroll --url URL --name NAME [--provider-kind community|professional]");
    println!("         [--organization NAME] [--region REGION]");
    println!("                         Register a community or professional provider node");
    println!("  heartbeat              Send one authenticated node heartbeat");
    println!("  rotate                 Rotate this node's API token and update local credentials");
    println!("  revoke                 Permanently revoke this node (asks for confirmation)");
}
