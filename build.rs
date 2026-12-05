use std::{env, path::PathBuf, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=NULL"); // forces the build script to run even when no file changed and a previous build is existent.
    link_libraries();
    use_bindgen();
}

/// This function is responsible for linking the required libraries
///
/// The function determines the target operating system and adds the necessary
/// search paths and library names to the build configuration using the `cargo` command.
fn link_libraries() {
    let crate_path = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let target = env::var("TARGET").unwrap();

    if target.contains("-apple-") {
        let library_path = crate_path.join("SDK/Libraries/Mac");
        println!(
            "cargo:rustc-link-search=framework={}",
            library_path.to_str().unwrap()
        );
        println!("cargo:rustc-link-lib=framework=XPLM");
        println!("cargo:rustc-link-lib=framework=XPWidgets");
    } else if target.contains("-linux-") {
        // Do nothing for Linux: the SDK ships no import libraries for Linux
        // (the stub libraries under SDK/Libraries/Lin are not needed); SDK
        // symbols are left undefined and discovered at runtime.
    } else if target.contains("-windows-") {
        let library_path = crate_path.join("SDK/Libraries/Win");
        println!("cargo:rustc-link-search={}", library_path.to_str().unwrap());
        if target.contains("x86_64") {
            println!("cargo:rustc-link-lib=XPLM_64");
            println!("cargo:rustc-link-lib=XPWidgets_64");
        } else {
            panic!(
                "xplm-sys does not support 32-bit Windows targets: X-Plane 12 is \
                 64-bit only and SDK 4.4.0 no longer ships 32-bit import libraries"
            );
        }
    } else {
        panic!("Target operating system not Mac OS, Linux, or Windows")
    }
}

/// Generates Rust bindings for a C header file using bindgen.
///
/// SDK surfaces introduced in X-Plane SDK 4.2.0 and later are gated behind
/// Cargo features (`xplm420`, `xplm430`, `xplm440`; each implies the older
/// ones) so that plugins targeting older X-Plane releases do not inadvertently
/// pick up newer APIs. Everything up to 4.1.x is always enabled.
///
/// # Panics
///
/// This function will panic if it fails to generate the bindings.
fn use_bindgen() {
    let path_combined = "src/combined.h";
    let out_dir = env::var("OUT_DIR").unwrap();
    let path_bindgen = Path::new(&out_dir).join("bindgen.rs");

    // Always-enabled SDK version macros. Note: there is no XPLM411 macro;
    // 4.1.1/4.1.2 were bugfix releases, so the ladder goes 410 -> 420.
    // XPLM302 was previously missing, which hid xplm_Phase_Modern3D.
    let mut clang_args = vec![
        "-ISDK/CHeaders/Widgets".to_string(),
        "-ISDK/CHeaders/XPLM".to_string(),
        "-DLIN=1".to_string(),
        "-DXPLM200".to_string(),
        "-DXPLM210".to_string(),
        "-DXPLM300".to_string(),
        "-DXPLM301".to_string(),
        "-DXPLM302".to_string(),
        "-DXPLM303".to_string(),
        "-DXPLM400".to_string(),
        "-DXPLM410".to_string(),
    ];

    // Gate the newer SDK version macros on the matching Cargo features.
    // Cargo exposes enabled features as CARGO_FEATURE_<UPPER_NAME> env vars.
    for (feature, macro_name) in [
        ("xplm420", "XPLM420"),
        ("xplm430", "XPLM430"),
        ("xplm440", "XPLM440"),
    ] {
        if env::var_os(format!("CARGO_FEATURE_{}", feature.to_uppercase())).is_some() {
            clang_args.push(format!("-D{}", macro_name));
        }
    }

    let mut bindings = bindgen::Builder::default()
        .header(path_combined)
        .layout_tests(false)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));
    for arg in clang_args {
        bindings = bindings.clang_arg(arg);
    }
    let bindings = bindings.generate().expect("Unable to generate bindings");

    bindings
        .write_to_file(path_bindgen)
        .expect("Couldn't write bindings!");
}
