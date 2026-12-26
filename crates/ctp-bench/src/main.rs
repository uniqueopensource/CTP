fn main() -> Result<(), Box<dyn std::error::Error>> {
    let r = ctp_bench::run(100)?;
    if std::env::args().any(|s| s == "--json") {
        println!("{}", serde_json::to_string_pretty(&r)?)
    } else {
        print!("{}", ctp_bench::markdown(&r))
    }
    Ok(())
}
