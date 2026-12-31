fn main() {
    let devkitpro = std::env::var("DEVKITPRO").expect("DEVKITPRO not defined");
    let arm_flags = "-march=armv6k -mfpu=vfp -mfloat-abi=hard -mtp=soft";

    let dst = cmake::Config::new("cpp")
        .no_default_flags(true)
        .define("CMAKE_TRY_COMPILE_TARGET_TYPE", "STATIC_LIBRARY")
        .define(
            "CMAKE_TOOLCHAIN_FILE",
            format!("{devkitpro}/cmake/3DS.cmake"),
        )
        .define("CMAKE_C_FLAGS", arm_flags)
        .define("CMAKE_CXX_FLAGS", arm_flags)
        .define("CMAKE_ASM_FLAGS", arm_flags)
        .build_target("cgxshim")
        .build();

    let build_dir = dst.join("build");
    println!("cargo:rustc-link-search=native={}", dst.display());
    println!("cargo:rustc-link-search=native={}", build_dir.display());
    println!(
        "cargo:rustc-link-search=native={}",
        build_dir.join("CitroGX").display()
    );
    println!("cargo:rustc-link-lib=static=cgxshim");
    println!("cargo:rustc-link-lib=static=citrogx");
    println!("cargo:rustc-link-lib=stdc++");

    println!("cargo:rerun-if-env-changed=DEVKITPRO");
    println!("cargo:rerun-if-changed=cpp");
    println!("cargo:rerun-if-changed=../external/CitroGX/src");
}
