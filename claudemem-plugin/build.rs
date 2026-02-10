use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // Only copy scripts during actual build, not when running as dependency
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target_dir = out_dir
        .ancestors()
        .nth(3) // Navigate up from build/<profile>/build/<hash>/out to target directory
        .expect("Cannot find target directory");

    let source_scripts_dir = PathBuf::from(".claude-plugin/scripts");
    let target_scripts_dir = target_dir.join("debug");

    // List of wrapper scripts to copy
    let wrapper_scripts = [
        "claudemem-plugin-start.sh",
        "claudemem-plugin-observation.sh",
        "claudemem-plugin-summarize.sh",
    ];

    for script in &wrapper_scripts {
        let source = source_scripts_dir.join(script);
        let dest = target_scripts_dir.join(script);

        if source.exists() {
            if let Err(e) = fs::copy(&source, &dest) {
                panic!("Failed to copy {}: {}", script, e);
            }
            // Make executable on Unix-like systems
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&dest).unwrap().permissions();
                perms.set_mode(0o755);
                if let Err(e) = fs::set_permissions(&dest, perms) {
                    panic!("Failed to set permissions for {}: {}", script, e);
                }
            }
        }
    }
}
