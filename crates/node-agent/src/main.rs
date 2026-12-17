use nelroot_cloud_node::detect_capabilities;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("status") | None => {
            let capabilities = detect_capabilities();
            println!("{}", serde_json::to_string_pretty(&capabilities)
                .expect("capabilities serialize"));
        }
        Some("check") => {
            let capabilities = detect_capabilities();
            println!("NELRoot Node preflight");
            println!("OS: {}", capabilities.operating_system);
            println!("Architecture: {:?}", capabilities.architecture);
            println!("Logical CPUs: {}", capabilities.resources.logical_cpus);
            println!("Total memory: {} MiB", capabilities.resources.memory_total_mb);
            if capabilities.architecture == nelroot_cloud_node::NodeArchitecture::Unsupported {
                eprintln!("This architecture is not supported by NELRoot Cloud 1.0.");
                std::process::exit(2);
            }
            if capabilities.resources.memory_total_mb < 512 {
                eprintln!("Warning: less than 512 MiB total memory detected.");
            }
            println!("Preflight completed. This build does not register a node or accept workloads.");
        }
        Some("help") | Some("--help") | Some("-h") => {
            println!("ncloud-node [status|check|help]");
            println!("  status  Print locally detected node capabilities as JSON");
            println!("  check   Run a read-only provider preflight");
        }
        Some(other) => {
            eprintln!("Unknown command: {other}");
            eprintln!("Run 'ncloud-node help'.");
            std::process::exit(2);
        }
    }
}
