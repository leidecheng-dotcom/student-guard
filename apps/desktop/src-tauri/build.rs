fn main() {
    // 嵌入构建时间（到分钟），便于识别 installed 构建、后续升级比对。
    println!(
        "cargo:rustc-env=BUILD_TIMESTAMP={}",
        chrono::Local::now().format("%Y-%m-%d %H:%M")
    );
    tauri_build::build();
}
