#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // 无头自检：验证平台层并输出 JSON，供 Windows 验收脚本断言。
    if args.iter().any(|a| a == "--selftest") {
        println!("{}", student_guard_lib::selftest_json());
        return;
    }
    let headless = args.iter().any(|a| a == "--headless");
    student_guard_lib::run(headless);
}
