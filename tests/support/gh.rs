// A local GitHub CLI stand-in for both Unix PTYs and Windows ConPTY.
fn main() {
    let request = std::env::args().skip(1).collect::<Vec<_>>().join("\n");
    std::fs::write("request", &request).unwrap();
    if request.contains("noauth") {
        eprintln!("gh auth login");
        std::process::exit(1);
    }
    if request.contains("empty") {
        println!("[]");
        return;
    }
    println!(
        "{}",
        r#"[{"number":6,"title":"Primero","state":"OPEN","url":"https://example.invalid/6"},{"number":9,"title":"Segundo","state":"OPEN","author":{"login":"demo"},"body":"Contenido de prueba","url":"https://example.invalid/9","headRefName":"dev","baseRefName":"main"}]"#
    );
}
